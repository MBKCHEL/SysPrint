_sysprint_completions() {
    local cur prev opts
    COMPREPLY=()
    cur="${COMP_WORDS[COMP_CWORD]}"
    prev="${COMP_WORDS[COMP_CWORD-1]}"

    opts="--generate-config --logo --logo-color --custom-logo-path --hide-system --hide-cpu --hide-gpu --hide-memory --hide-other --hide-disks --fast-mode --compact-mode --show-sysprint-start-time --alloc-report --help"

    case "${prev}" in
        --config|--custom-logo-path)
            COMPREPLY=( $(compgen -f -- "${cur}") )
            return 0
            ;;
    esac

    if [[ ${cur} == -* ]]; then
        COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
        return 0
    fi
}

complete -F _sysprint_completions sysprint
