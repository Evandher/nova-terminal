# Session-local integration for Git Bash; no global profile changes.
if [[ -n "$NOVA_DATA_DIR" ]]; then
    HISTFILE="${NOVA_DATA_DIR//\\//}/bash-history.txt"
fi
[[ "$NOVA_TEST" == 1 ]] && HISTFILE=/dev/null
__nova_running=0
__nova_prompt() {
    local result=$?
    printf '\033]777;end;%s\007' "$result"
    printf '\033]777;cwd;%s\007' "$(pwd -W | base64 -w0)"
    __nova_running=0
}
__nova_debug() {
    [[ "$BASH_COMMAND" == __nova_prompt* || "$__nova_running" == 1 ]] && return
    __nova_running=1
    local command
    command=$(HISTTIMEFORMAT= history 1)
    command=${command#*[0-9]  }
    printf '\033]777;begin;%s\007' "$(printf '%s' "$command" | base64 -w0)"
}
PROMPT_COMMAND=__nova_prompt
trap '__nova_debug' DEBUG
