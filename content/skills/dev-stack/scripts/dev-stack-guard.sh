#!/bin/bash
# the only reader of tools/dev-stack.md: blocks raw service commands, runs mapped operations for session hooks

# Blocked: docker compose|docker-compose up, docker run, bun|npm|pnpm|yarn [run] dev,
# bun|npm run migrate, and migrate, goose, drizzle-kit migrate, prisma migrate (also behind npx, bunx, pnpm exec, pnpm dlx).
# Matching skips option tokens, so `docker compose -f x.yml up` is blocked like `docker compose up`.
BLOCK_MESSAGE="Use the repo's dev-stack commands in .agents/atlas/tools/dev-stack.md instead of starting services directly."
STALE_HASH_MESSAGE="dev-stack: .agents/atlas/tools/dev-stack.md changed since /dev-stack installed it; rerun /dev-stack to run it from session hooks"

repo_root=${CLAUDE_PROJECT_DIR:-$(git rev-parse --show-toplevel 2>/dev/null)}
entry="$repo_root/.agents/atlas/tools/dev-stack.md"
recorded_hash_file="$repo_root/.agents/hooks/dev-stack.sha256"

# Keys are read from the frontmatter only, so a body line can't become a command.
mapped_command() {
    [ -f "$entry" ] || return 0
    awk 'NR == 1 { if ($0 != "---") exit; next } /^---[[:space:]]*$/ { exit } { print }' "$entry" |
        grep -m1 "^$1:" |
        sed -E "s/^$1:[[:space:]]*//; s/[[:space:]]+#.*$//; s/^\"(.*)\"$/\1/; s/^'(.*)'$/\1/"
}

entry_hash() {
    [ -f "$entry" ] || return 0
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$entry" | awk '{ print $1 }'
    else
        shasum -a 256 "$entry" | awk '{ print $1 }'
    fi
}

if [ "$1" = "--hash" ]; then
    entry_hash
    exit 0
fi

if [ "$1" = "--run" ]; then
    case "$2" in
        up | down | status | reap) ;;
        *) exit 0 ;;
    esac
    operation_command=$(mapped_command "$2")
    [ -n "$operation_command" ] || exit 0
    recorded_hash=""
    [ -f "$recorded_hash_file" ] && read -r recorded_hash <"$recorded_hash_file"
    if [ -z "$recorded_hash" ] || [ "$recorded_hash" != "$(entry_hash)" ]; then
        echo "$STALE_HASH_MESSAGE" >&2
        exit 0
    fi
    cd "$repo_root" || exit 0
    if [ "$3" = "--detach" ]; then
        nohup bash -c "$operation_command" >/dev/null 2>&1 </dev/null &
        exit 0
    fi
    exec bash -c "$operation_command" </dev/null
fi

if [ $# -gt 0 ]; then
    tool_command=$1
else
    if ! command -v jq >/dev/null 2>&1; then
        echo "dev-stack guard: jq is not installed, so this command was not checked" >&2
        exit 1
    fi
    tool_command=$(jq -r '.tool_input.command // empty')
fi

for key in up down status reap; do
    allowed=$(mapped_command "$key")
    [ -n "$allowed" ] || continue
    for form in "$allowed" "cd $repo_root && $allowed" "cd \"$repo_root\" && $allowed" "cd '$repo_root' && $allowed"; do
        if [ "$tool_command" = "$form" ]; then
            exit 0
        fi
    done
done

# One left-to-right pass over the whole command prints one command segment per line.
# Segments break at unquoted newlines, && || ; | & ( ) and backticks; a heredoc body is skipped.
# keep=0 replaces each quoted string with _, so quoted text is never a command.
# keep=1 keeps quoted text (with spaces as \002), so a quoted path or flag still counts.
SEGMENTS_AWK='
function literal(c) { return (c == " " || c == "\t" || c == "\n") ? "\002" : c }
function flush() { if (segment != "") print segment; segment = "" }
BEGIN { RS = "\001" }
{
    text = $0; n = length(text); quote = ""; delimiter = ""; i = 1
    while (i <= n) {
        c = substr(text, i, 1); two = substr(text, i, 2); three = substr(text, i, 3)
        if (quote != "") {
            if (c == "\\" && quote == dq) {
                if (keep) segment = segment literal(substr(text, i + 1, 1))
                i += 2; continue
            }
            if (c == quote) { quote = ""; if (!keep) segment = segment "_" }
            else if (keep) segment = segment literal(c)
            i++; continue
        }
        if (c == "\\") {
            following = substr(text, i + 1, 1)
            if (following != "\n") segment = segment literal(following)
            i += 2; continue
        }
        if (c == sq || c == dq) { quote = c; i++; continue }
        if (three == "<<<") { segment = segment three; i += 3; continue }
        if (two == "<<") {
            j = i + 2; heredoc_dash = 0
            if (substr(text, j, 1) == "-") { heredoc_dash = 1; j++ }
            while (substr(text, j, 1) == " " || substr(text, j, 1) == "\t") j++
            word = ""; opener = substr(text, j, 1)
            if (opener == sq || opener == dq) {
                j++
                while (j <= n && substr(text, j, 1) != opener) { word = word substr(text, j, 1); j++ }
                j++
            } else {
                while (j <= n && substr(text, j, 1) !~ /[ \t\n;&|()<>]/) { word = word substr(text, j, 1); j++ }
            }
            delimiter = word; segment = segment "<<"; i = j; continue
        }
        if (c == "\n") {
            flush(); i++
            if (delimiter != "") {
                pos = i; found = 0
                while (pos <= n) {
                    eol = index(substr(text, pos), "\n")
                    if (eol == 0) { line = substr(text, pos); after = n + 1 }
                    else { line = substr(text, pos, eol - 1); after = pos + eol }
                    if (heredoc_dash) sub(/^\t+/, "", line)
                    if (line == delimiter) { found = 1; break }
                    pos = after
                }
                if (found) i = after
                delimiter = ""
            }
            continue
        }
        if (two == "&&" || two == "||") { flush(); i += 2; continue }
        if (c == ";" || c == "|" || c == "&" || c == "(" || c == ")" || c == "`") { flush(); i++; continue }
        segment = segment c; i++
    }
    flush()
}'

segments() {
    printf '%s\n' "$tool_command" | awk -v keep="$1" -v sq="'" -v dq='"' "$SEGMENTS_AWK"
}

# Sets `words` to the segment's words without leading env assignments or a leading `{`.
split_segment() {
    read -ra words <<<"$1"
    while [ ${#words[@]} -gt 0 ]; do
        if [ "${words[0]}" = "{" ] || [[ ${words[0]} =~ ^[A-Za-z_][A-Za-z0-9_]*= ]]; then
            words=("${words[@]:1}")
        else
            break
        fi
    done
}

# Moves word_index past option tokens. A flag's value is the next token unless that token
# is a flag, the flag is --name=value, or the token is one of the stop words given as arguments.
skip_options() {
    local stop is_stop
    while [ "$word_index" -lt "${#words[@]}" ]; do
        case "${words[$word_index]}" in
            -*) ;;
            *) return 0 ;;
        esac
        word_index=$((word_index + 1))
        [ "$word_index" -lt "${#words[@]}" ] || return 0
        case "${words[$((word_index - 1))]}" in *=*) continue ;; esac
        case "${words[$word_index]}" in -*) continue ;; esac
        is_stop=0
        for stop in "$@"; do
            [ "${words[$word_index]}" = "$stop" ] && is_stop=1
        done
        [ "$is_stop" -eq 1 ] || word_index=$((word_index + 1))
    done
}

current_word() {
    printf '%s' "${words[$word_index]:-}"
}

is_migration_command() {
    word_index=$1
    case "$(current_word)" in
        migrate | goose) return 0 ;;
        drizzle-kit | prisma)
            word_index=$((word_index + 1))
            skip_options migrate
            [ "$(current_word)" = "migrate" ]
            return
            ;;
    esac
    return 1
}

is_blocked_segment() {
    [ ${#words[@]} -gt 0 ] || return 1
    local tool=${words[0]} package_run=0
    word_index=1
    case "$tool" in
        docker)
            skip_options compose run
            case "$(current_word)" in
                run) return 0 ;;
                compose)
                    word_index=$((word_index + 1))
                    skip_options up
                    [ "$(current_word)" = "up" ]
                    return
                    ;;
            esac
            return 1
            ;;
        docker-compose)
            skip_options up
            [ "$(current_word)" = "up" ]
            return
            ;;
        npx | bunx)
            skip_options prisma drizzle-kit goose migrate
            is_migration_command "$word_index"
            return
            ;;
        bun | npm | pnpm | yarn)
            skip_options run dev exec dlx
            case "$(current_word)" in
                dev) return 0 ;;
                exec | dlx)
                    [ "$tool" = "pnpm" ] || return 1
                    word_index=$((word_index + 1))
                    skip_options prisma drizzle-kit goose migrate
                    is_migration_command "$word_index"
                    return
                    ;;
                run) package_run=1 ;;
                *) return 1 ;;
            esac
            word_index=$((word_index + 1))
            skip_options dev migrate
            case "$(current_word)" in
                dev) return 0 ;;
                migrate) [ "$tool" = "bun" ] || [ "$tool" = "npm" ] ;;
                *) return 1 ;;
            esac
            return
            ;;
    esac
    is_migration_command 0
}

# True when the segment's command word is dev-stack-guard.sh (optionally behind bash or sh) and --run follows it.
is_guard_run_call() {
    local index=0 line word call
    [ ${#words[@]} -gt 0 ] || return 1
    while :; do
        case "${words[$index]:-}" in
            bash | sh | nohup | exec | command) ;;
            *) break ;;
        esac
        index=$((index + 1))
        while [[ ${words[$index]:-} == -* ]]; do index=$((index + 1)); done
    done
    line="${words[*]:$index}"
    read -ra call <<<"${line//$'\002'/ }"
    case "${call[0]##*/}" in
        dev-stack-guard.sh) ;;
        *) return 1 ;;
    esac
    for word in "${call[@]:1}"; do
        [ "$word" = "--run" ] && return 0
    done
    return 1
}

while IFS= read -r segment; do
    split_segment "$segment"
    if is_guard_run_call; then
        echo "--run is for session hooks only. $BLOCK_MESSAGE" >&2
        exit 2
    fi
done < <(segments 1)

while IFS= read -r segment; do
    split_segment "$segment"
    if is_blocked_segment; then
        echo "$BLOCK_MESSAGE" >&2
        exit 2
    fi
done < <(segments 0)

exit 0
