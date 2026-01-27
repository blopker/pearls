//! Custom shell completion script generators with dynamic issue ID completion

/// Generate Bash completion script with dynamic ID completion
pub fn generate_bash() -> &'static str {
    r##"_pearl() {
    local i cur prev opts cmd
    COMPREPLY=()
    cur="${COMP_WORDS[COMP_CWORD]}"
    prev="${COMP_WORDS[COMP_CWORD-1]}"
    cmd=""
    opts=""

    # Build the command path
    for i in "${COMP_WORDS[@]:0:COMP_CWORD}"; do
        case "${cmd},${i}" in
            ",$1")
                cmd="pearl"
                ;;
            pearl,blocked)
                cmd="pearl__blocked"
                ;;
            pearl,children)
                cmd="pearl__children"
                ;;
            pearl,close)
                cmd="pearl__close"
                ;;
            pearl,completions)
                cmd="pearl__completions"
                ;;
            pearl,create)
                cmd="pearl__create"
                ;;
            pearl,delete)
                cmd="pearl__delete"
                ;;
            pearl,dep)
                cmd="pearl__dep"
                ;;
            pearl__dep,add)
                cmd="pearl__dep__add"
                ;;
            pearl__dep,rm)
                cmd="pearl__dep__rm"
                ;;
            pearl__dep,tree)
                cmd="pearl__dep__tree"
                ;;
            pearl,init)
                cmd="pearl__init"
                ;;
            pearl,label)
                cmd="pearl__label"
                ;;
            pearl__label,add)
                cmd="pearl__label__add"
                ;;
            pearl__label,rm)
                cmd="pearl__label__rm"
                ;;
            pearl,list)
                cmd="pearl__list"
                ;;
            pearl,ready)
                cmd="pearl__ready"
                ;;
            pearl,reopen)
                cmd="pearl__reopen"
                ;;
            pearl,search)
                cmd="pearl__search"
                ;;
            pearl,show)
                cmd="pearl__show"
                ;;
            pearl,stats)
                cmd="pearl__stats"
                ;;
            pearl,update)
                cmd="pearl__update"
                ;;
            *)
                ;;
        esac
    done

    # Helper function for dynamic ID completion
    # Usage: _pearl_complete_ids [--only-status STATUS] [--exclude-status STATUS]
    _pearl_complete_ids() {
        local completions
        completions=$(pearl _complete ids "$cur" -f bash "$@" 2>/dev/null)
        if [[ -n "$completions" ]]; then
            local IFS=$'\n'
            COMPREPLY=($(compgen -W "$completions" -- "$cur"))
        fi
    }

    case "${cmd}" in
        pearl)
            opts="init create show search list update close reopen delete ready blocked children dep label stats completions help"
            COMPREPLY=($(compgen -W "${opts}" -- "${cur}"))
            return 0
            ;;
        pearl__show)
            if [[ ${cur} == -* ]]; then
                opts="--json --help"
                COMPREPLY=($(compgen -W "${opts}" -- "${cur}"))
            else
                _pearl_complete_ids
            fi
            return 0
            ;;
        pearl__update)
            if [[ ${cur} == -* ]]; then
                opts="--title --description --status --priority --type --assignee --clear-assignee --parent --clear-parent --json --help"
                COMPREPLY=($(compgen -W "${opts}" -- "${cur}"))
            else
                _pearl_complete_ids
            fi
            return 0
            ;;
        pearl__close)
            if [[ ${cur} == -* ]]; then
                opts="--json --help"
                COMPREPLY=($(compgen -W "${opts}" -- "${cur}"))
            else
                _pearl_complete_ids --exclude-status closed
            fi
            return 0
            ;;
        pearl__reopen)
            if [[ ${cur} == -* ]]; then
                opts="--json --help"
                COMPREPLY=($(compgen -W "${opts}" -- "${cur}"))
            else
                _pearl_complete_ids --only-status closed
            fi
            return 0
            ;;
        pearl__delete)
            if [[ ${cur} == -* ]]; then
                opts="--force --json --help"
                COMPREPLY=($(compgen -W "${opts}" -- "${cur}"))
            else
                _pearl_complete_ids
            fi
            return 0
            ;;
        pearl__children)
            if [[ ${cur} == -* ]]; then
                opts="--recursive --json --help"
                COMPREPLY=($(compgen -W "${opts}" -- "${cur}"))
            else
                _pearl_complete_ids
            fi
            return 0
            ;;
        pearl__dep)
            opts="add rm tree help"
            COMPREPLY=($(compgen -W "${opts}" -- "${cur}"))
            return 0
            ;;
        pearl__dep__add)
            case "${prev}" in
                --blocked-by|--related)
                    _pearl_complete_ids
                    return 0
                    ;;
            esac
            if [[ ${cur} == -* ]]; then
                opts="--blocked-by --related --json --help"
                COMPREPLY=($(compgen -W "${opts}" -- "${cur}"))
            else
                _pearl_complete_ids
            fi
            return 0
            ;;
        pearl__dep__rm)
            case "${prev}" in
                --blocked-by|--related)
                    _pearl_complete_ids
                    return 0
                    ;;
            esac
            if [[ ${cur} == -* ]]; then
                opts="--blocked-by --related --json --help"
                COMPREPLY=($(compgen -W "${opts}" -- "${cur}"))
            else
                _pearl_complete_ids
            fi
            return 0
            ;;
        pearl__dep__tree)
            if [[ ${cur} == -* ]]; then
                opts="--json --help"
                COMPREPLY=($(compgen -W "${opts}" -- "${cur}"))
            else
                _pearl_complete_ids
            fi
            return 0
            ;;
        pearl__label)
            opts="add rm help"
            COMPREPLY=($(compgen -W "${opts}" -- "${cur}"))
            return 0
            ;;
        pearl__label__add)
            if [[ ${cur} == -* ]]; then
                opts="--json --help"
                COMPREPLY=($(compgen -W "${opts}" -- "${cur}"))
            else
                # First positional arg is ID, rest are labels
                local arg_count=0
                for word in "${COMP_WORDS[@]:2}"; do
                    [[ "$word" != -* ]] && ((arg_count++))
                done
                if [[ $arg_count -le 1 ]]; then
                    _pearl_complete_ids
                fi
            fi
            return 0
            ;;
        pearl__label__rm)
            if [[ ${cur} == -* ]]; then
                opts="--json --help"
                COMPREPLY=($(compgen -W "${opts}" -- "${cur}"))
            else
                local arg_count=0
                for word in "${COMP_WORDS[@]:2}"; do
                    [[ "$word" != -* ]] && ((arg_count++))
                done
                if [[ $arg_count -le 1 ]]; then
                    _pearl_complete_ids
                fi
            fi
            return 0
            ;;
        pearl__create)
            case "${prev}" in
                --parent|--blocked-by)
                    _pearl_complete_ids
                    return 0
                    ;;
                -t|--type)
                    opts="bug feature task epic"
                    COMPREPLY=($(compgen -W "${opts}" -- "${cur}"))
                    return 0
                    ;;
                -p|--priority)
                    opts="0 1 2 3 4"
                    COMPREPLY=($(compgen -W "${opts}" -- "${cur}"))
                    return 0
                    ;;
            esac
            opts="-d --description -p --priority -t --type -a --assignee -l --labels --parent --blocked-by --json --help"
            COMPREPLY=($(compgen -W "${opts}" -- "${cur}"))
            return 0
            ;;
        pearl__list)
            case "${prev}" in
                --parent)
                    _pearl_complete_ids
                    return 0
                    ;;
                -s|--status)
                    opts="open in_progress closed"
                    COMPREPLY=($(compgen -W "${opts}" -- "${cur}"))
                    return 0
                    ;;
                -t|--type)
                    opts="bug feature task epic"
                    COMPREPLY=($(compgen -W "${opts}" -- "${cur}"))
                    return 0
                    ;;
                -p|--priority)
                    opts="0 1 2 3 4"
                    COMPREPLY=($(compgen -W "${opts}" -- "${cur}"))
                    return 0
                    ;;
            esac
            opts="-s --status -p --priority -t --type -a --assignee -l --label --parent --roots --json --help"
            COMPREPLY=($(compgen -W "${opts}" -- "${cur}"))
            return 0
            ;;
        pearl__search)
            opts="--json --help"
            COMPREPLY=($(compgen -W "${opts}" -- "${cur}"))
            return 0
            ;;
        pearl__ready)
            case "${prev}" in
                -p|--priority)
                    opts="0 1 2 3 4"
                    COMPREPLY=($(compgen -W "${opts}" -- "${cur}"))
                    return 0
                    ;;
            esac
            opts="-l --limit -p --priority -a --assignee --json --help"
            COMPREPLY=($(compgen -W "${opts}" -- "${cur}"))
            return 0
            ;;
        pearl__blocked)
            opts="--json --help"
            COMPREPLY=($(compgen -W "${opts}" -- "${cur}"))
            return 0
            ;;
        pearl__stats)
            opts="--json --help"
            COMPREPLY=($(compgen -W "${opts}" -- "${cur}"))
            return 0
            ;;
        pearl__init)
            opts="--help"
            COMPREPLY=($(compgen -W "${opts}" -- "${cur}"))
            return 0
            ;;
        pearl__completions)
            opts="bash zsh fish"
            COMPREPLY=($(compgen -W "${opts}" -- "${cur}"))
            return 0
            ;;
        *)
            COMPREPLY=()
            ;;
    esac
}

complete -F _pearl pearl
"##
}

/// Generate Zsh completion script with dynamic ID completion
pub fn generate_zsh() -> &'static str {
    r##"#compdef pearl

autoload -U is-at-least

_pearl_complete_ids() {
    local -a completions
    local line
    while IFS= read -r line; do
        [[ -n "$line" ]] && completions+=("$line")
    done < <(pearl _complete ids "${words[CURRENT]}" -f zsh "$@" 2>/dev/null)
    if (( ${#completions} )); then
        _describe -t ids 'issue ID' completions
    fi
}

_pearl_complete_ids_open() {
    _pearl_complete_ids --exclude-status closed
}

_pearl_complete_ids_closed() {
    _pearl_complete_ids --only-status closed
}

_pearl() {
    local context state state_descr line
    typeset -A opt_args

    _arguments -C \
        "1: :_pearl_commands" \
        "*::arg:->args"

    case "$state" in
        args)
            case $line[1] in
                show)
                    _arguments -s \
                        '--json[Output as JSON]' \
                        '(-): :_pearl_complete_ids'
                    ;;
                update)
                    _arguments -s \
                        '--title=[New title]:title:' \
                        '(-d --description)'{-d,--description}'=[New description]:description:' \
                        '(-s --status)'{-s,--status}'=[New status]:status:(open in_progress closed)' \
                        '(-p --priority)'{-p,--priority}'=[New priority]:priority:(0 1 2 3 4)' \
                        '(-t --type)'{-t,--type}'=[New type]:type:(bug feature task epic)' \
                        '(-a --assignee)'{-a,--assignee}'=[New assignee]:assignee:' \
                        '--clear-assignee[Clear assignee]' \
                        '--parent=[New parent issue ID]:parent ID:_pearl_complete_ids' \
                        '--clear-parent[Clear parent]' \
                        '--json[Output as JSON]' \
                        '(-): :_pearl_complete_ids'
                    ;;
                close)
                    _arguments -s \
                        '--json[Output as JSON]' \
                        '*: :_pearl_complete_ids_open'
                    ;;
                reopen)
                    _arguments -s \
                        '--json[Output as JSON]' \
                        '(-): :_pearl_complete_ids_closed'
                    ;;
                delete)
                    _arguments -s \
                        '(-f --force)'{-f,--force}'[Force delete]' \
                        '--json[Output as JSON]' \
                        '*: :_pearl_complete_ids'
                    ;;
                children)
                    _arguments -s \
                        '(-r --recursive)'{-r,--recursive}'[Show recursive tree]' \
                        '--json[Output as JSON]' \
                        '(-): :_pearl_complete_ids'
                    ;;
                create)
                    _arguments -s \
                        '(-d --description)'{-d,--description}'=[Description]:description:' \
                        '(-p --priority)'{-p,--priority}'=[Priority]:priority:(0 1 2 3 4)' \
                        '(-t --type)'{-t,--type}'=[Type]:type:(bug feature task epic)' \
                        '(-a --assignee)'{-a,--assignee}'=[Assignee]:assignee:' \
                        '(-l --labels)'{-l,--labels}'=[Labels]:labels:' \
                        '--parent=[Parent issue ID]:parent ID:_pearl_complete_ids' \
                        '*--blocked-by=[Blocker issue ID]:blocker ID:_pearl_complete_ids' \
                        '--json[Output as JSON]' \
                        '(-):title:'
                    ;;
                list)
                    _arguments -s \
                        '(-s --status)'{-s,--status}'=[Filter by status]:status:(open in_progress closed)' \
                        '(-p --priority)'{-p,--priority}'=[Filter by priority]:priority:(0 1 2 3 4)' \
                        '(-t --type)'{-t,--type}'=[Filter by type]:type:(bug feature task epic)' \
                        '(-a --assignee)'{-a,--assignee}'=[Filter by assignee]:assignee:' \
                        '(-l --label)'{-l,--label}'=[Filter by label]:label:' \
                        '--parent=[Show children of this issue]:parent ID:_pearl_complete_ids' \
                        '--roots[Show only root issues]' \
                        '--json[Output as JSON]'
                    ;;
                search)
                    _arguments -s \
                        '--json[Output as JSON]' \
                        '(-):query:'
                    ;;
                ready)
                    _arguments -s \
                        '(-l --limit)'{-l,--limit}'=[Maximum results]:limit:' \
                        '(-p --priority)'{-p,--priority}'=[Filter by priority]:priority:(0 1 2 3 4)' \
                        '(-a --assignee)'{-a,--assignee}'=[Filter by assignee]:assignee:' \
                        '--json[Output as JSON]'
                    ;;
                blocked)
                    _arguments -s '--json[Output as JSON]'
                    ;;
                stats)
                    _arguments -s '--json[Output as JSON]'
                    ;;
                init)
                    _arguments -s
                    ;;
                dep)
                    _pearl_dep
                    ;;
                label)
                    _pearl_label
                    ;;
                completions)
                    _arguments -s '(-):shell:(bash zsh fish)'
                    ;;
            esac
            ;;
    esac
}

_pearl_commands() {
    local -a commands
    commands=(
        'init:Initialize a new pearls repository'
        'create:Create a new issue'
        'show:Show issue details'
        'search:Search issues by title and description'
        'list:List issues'
        'update:Update an issue'
        'close:Close issue(s)'
        'reopen:Reopen a closed issue'
        'delete:Delete issue(s)'
        'ready:Show issues ready to work on'
        'blocked:Show blocked issues'
        'children:Show children of an issue'
        'dep:Manage dependencies'
        'label:Manage labels'
        'stats:Show statistics'
        'completions:Generate shell completions'
    )
    _describe -t commands 'pearl command' commands
}

_pearl_dep() {
    local context state state_descr line
    typeset -A opt_args

    _arguments -C \
        "1: :_pearl_dep_commands" \
        "*::arg:->args"

    case "$state" in
        args)
            case $line[1] in
                add|rm)
                    _arguments -s \
                        '--blocked-by=[Blocker issue]:blocker ID:_pearl_complete_ids' \
                        '--related=[Related issue]:related ID:_pearl_complete_ids' \
                        '--json[Output as JSON]' \
                        '(-): :_pearl_complete_ids'
                    ;;
                tree)
                    _arguments -s \
                        '--json[Output as JSON]' \
                        '(-): :_pearl_complete_ids'
                    ;;
            esac
            ;;
    esac
}

_pearl_dep_commands() {
    local -a commands
    commands=(
        'add:Add a dependency'
        'rm:Remove a dependency'
        'tree:Show dependency tree'
    )
    _describe -t commands 'dep subcommand' commands
}

_pearl_label() {
    local context state state_descr line
    typeset -A opt_args

    _arguments -C \
        "1: :_pearl_label_commands" \
        "*::arg:->args"

    case "$state" in
        args)
            case $line[1] in
                add|rm)
                    _arguments -s \
                        '--json[Output as JSON]' \
                        '(-): :_pearl_complete_ids' \
                        '*:labels:'
                    ;;
            esac
            ;;
    esac
}

_pearl_label_commands() {
    local -a commands
    commands=(
        'add:Add label(s) to an issue'
        'rm:Remove label(s) from an issue'
    )
    _describe -t commands 'label subcommand' commands
}

if [ "$funcstack[1]" = "_pearl" ]; then
    _pearl "$@"
else
    compdef _pearl pearl
fi
"##
}

/// Generate Fish completion script with dynamic ID completion
pub fn generate_fish() -> &'static str {
    r##"# Fish completion for pearl

function __pearl_complete_ids
    pearl _complete ids (commandline -ct) -f fish $argv 2>/dev/null
end

function __pearl_complete_ids_open
    __pearl_complete_ids --exclude-status closed
end

function __pearl_complete_ids_closed
    __pearl_complete_ids --only-status closed
end

function __pearl_needs_command
    set -l cmd (commandline -opc)
    if test (count $cmd) -eq 1
        return 0
    end
    return 1
end

function __pearl_using_subcommand
    set -l cmd (commandline -opc)
    if test (count $cmd) -ge 2
        if test "$argv[1]" = "$cmd[2]"
            return 0
        end
    end
    return 1
end

function __pearl_using_subsubcommand
    set -l cmd (commandline -opc)
    if test (count $cmd) -ge 3
        if test "$argv[1]" = "$cmd[2]" -a "$argv[2]" = "$cmd[3]"
            return 0
        end
    end
    return 1
end

# Disable file completions for pearl
complete -c pearl -f

# Main commands
complete -c pearl -n __pearl_needs_command -a init -d 'Initialize a new pearls repository'
complete -c pearl -n __pearl_needs_command -a create -d 'Create a new issue'
complete -c pearl -n __pearl_needs_command -a show -d 'Show issue details'
complete -c pearl -n __pearl_needs_command -a search -d 'Search issues by title and description'
complete -c pearl -n __pearl_needs_command -a list -d 'List issues'
complete -c pearl -n __pearl_needs_command -a update -d 'Update an issue'
complete -c pearl -n __pearl_needs_command -a close -d 'Close issue(s)'
complete -c pearl -n __pearl_needs_command -a reopen -d 'Reopen a closed issue'
complete -c pearl -n __pearl_needs_command -a delete -d 'Delete issue(s)'
complete -c pearl -n __pearl_needs_command -a ready -d 'Show issues ready to work on'
complete -c pearl -n __pearl_needs_command -a blocked -d 'Show blocked issues'
complete -c pearl -n __pearl_needs_command -a children -d 'Show children of an issue'
complete -c pearl -n __pearl_needs_command -a dep -d 'Manage dependencies'
complete -c pearl -n __pearl_needs_command -a label -d 'Manage labels'
complete -c pearl -n __pearl_needs_command -a stats -d 'Show statistics'
complete -c pearl -n __pearl_needs_command -a completions -d 'Generate shell completions'

# show command - ID completion
complete -c pearl -n '__pearl_using_subcommand show' -a '(__pearl_complete_ids)'
complete -c pearl -n '__pearl_using_subcommand show' -l json -d 'Output as JSON'

# update command - ID completion
complete -c pearl -n '__pearl_using_subcommand update' -a '(__pearl_complete_ids)'
complete -c pearl -n '__pearl_using_subcommand update' -l title -d 'New title'
complete -c pearl -n '__pearl_using_subcommand update' -s d -l description -d 'New description'
complete -c pearl -n '__pearl_using_subcommand update' -s s -l status -xa 'open in_progress closed' -d 'New status'
complete -c pearl -n '__pearl_using_subcommand update' -s p -l priority -xa '0 1 2 3 4' -d 'New priority'
complete -c pearl -n '__pearl_using_subcommand update' -s t -l type -xa 'bug feature task epic' -d 'New type'
complete -c pearl -n '__pearl_using_subcommand update' -s a -l assignee -d 'New assignee'
complete -c pearl -n '__pearl_using_subcommand update' -l clear-assignee -d 'Clear assignee'
complete -c pearl -n '__pearl_using_subcommand update' -l parent -xa '(__pearl_complete_ids)' -d 'New parent issue ID'
complete -c pearl -n '__pearl_using_subcommand update' -l clear-parent -d 'Clear parent'
complete -c pearl -n '__pearl_using_subcommand update' -l json -d 'Output as JSON'

# close command - ID completion (only non-closed issues)
complete -c pearl -n '__pearl_using_subcommand close' -a '(__pearl_complete_ids_open)'
complete -c pearl -n '__pearl_using_subcommand close' -l json -d 'Output as JSON'

# reopen command - ID completion (only closed issues)
complete -c pearl -n '__pearl_using_subcommand reopen' -a '(__pearl_complete_ids_closed)'
complete -c pearl -n '__pearl_using_subcommand reopen' -l json -d 'Output as JSON'

# delete command - ID completion
complete -c pearl -n '__pearl_using_subcommand delete' -a '(__pearl_complete_ids)'
complete -c pearl -n '__pearl_using_subcommand delete' -s f -l force -d 'Force delete'
complete -c pearl -n '__pearl_using_subcommand delete' -l json -d 'Output as JSON'

# children command - ID completion
complete -c pearl -n '__pearl_using_subcommand children' -a '(__pearl_complete_ids)'
complete -c pearl -n '__pearl_using_subcommand children' -s r -l recursive -d 'Show recursive tree'
complete -c pearl -n '__pearl_using_subcommand children' -l json -d 'Output as JSON'

# create command
complete -c pearl -n '__pearl_using_subcommand create' -s d -l description -d 'Description'
complete -c pearl -n '__pearl_using_subcommand create' -s p -l priority -xa '0 1 2 3 4' -d 'Priority'
complete -c pearl -n '__pearl_using_subcommand create' -s t -l type -xa 'bug feature task epic' -d 'Issue type'
complete -c pearl -n '__pearl_using_subcommand create' -s a -l assignee -d 'Assignee'
complete -c pearl -n '__pearl_using_subcommand create' -s l -l labels -d 'Labels (comma-separated)'
complete -c pearl -n '__pearl_using_subcommand create' -l parent -xa '(__pearl_complete_ids)' -d 'Parent issue ID'
complete -c pearl -n '__pearl_using_subcommand create' -l blocked-by -xa '(__pearl_complete_ids)' -d 'Blocker issue ID'
complete -c pearl -n '__pearl_using_subcommand create' -l json -d 'Output as JSON'

# list command
complete -c pearl -n '__pearl_using_subcommand list' -s s -l status -xa 'open in_progress closed' -d 'Filter by status'
complete -c pearl -n '__pearl_using_subcommand list' -s p -l priority -xa '0 1 2 3 4' -d 'Filter by priority'
complete -c pearl -n '__pearl_using_subcommand list' -s t -l type -xa 'bug feature task epic' -d 'Filter by type'
complete -c pearl -n '__pearl_using_subcommand list' -s a -l assignee -d 'Filter by assignee'
complete -c pearl -n '__pearl_using_subcommand list' -s l -l label -d 'Filter by label'
complete -c pearl -n '__pearl_using_subcommand list' -l parent -xa '(__pearl_complete_ids)' -d 'Show children of issue'
complete -c pearl -n '__pearl_using_subcommand list' -l roots -d 'Show only root issues'
complete -c pearl -n '__pearl_using_subcommand list' -l json -d 'Output as JSON'

# search command
complete -c pearl -n '__pearl_using_subcommand search' -l json -d 'Output as JSON'

# ready command
complete -c pearl -n '__pearl_using_subcommand ready' -s l -l limit -d 'Maximum number of results'
complete -c pearl -n '__pearl_using_subcommand ready' -s p -l priority -xa '0 1 2 3 4' -d 'Filter by priority'
complete -c pearl -n '__pearl_using_subcommand ready' -s a -l assignee -d 'Filter by assignee'
complete -c pearl -n '__pearl_using_subcommand ready' -l json -d 'Output as JSON'

# blocked command
complete -c pearl -n '__pearl_using_subcommand blocked' -l json -d 'Output as JSON'

# stats command
complete -c pearl -n '__pearl_using_subcommand stats' -l json -d 'Output as JSON'

# completions command
complete -c pearl -n '__pearl_using_subcommand completions' -xa 'bash zsh fish'

# dep subcommands
complete -c pearl -n '__pearl_using_subcommand dep; and not __fish_seen_subcommand_from add rm tree' -a add -d 'Add a dependency'
complete -c pearl -n '__pearl_using_subcommand dep; and not __fish_seen_subcommand_from add rm tree' -a rm -d 'Remove a dependency'
complete -c pearl -n '__pearl_using_subcommand dep; and not __fish_seen_subcommand_from add rm tree' -a tree -d 'Show dependency tree'

complete -c pearl -n '__pearl_using_subsubcommand dep add' -a '(__pearl_complete_ids)'
complete -c pearl -n '__pearl_using_subsubcommand dep add' -l blocked-by -xa '(__pearl_complete_ids)' -d 'Blocker issue'
complete -c pearl -n '__pearl_using_subsubcommand dep add' -l related -xa '(__pearl_complete_ids)' -d 'Related issue'
complete -c pearl -n '__pearl_using_subsubcommand dep add' -l json -d 'Output as JSON'

complete -c pearl -n '__pearl_using_subsubcommand dep rm' -a '(__pearl_complete_ids)'
complete -c pearl -n '__pearl_using_subsubcommand dep rm' -l blocked-by -xa '(__pearl_complete_ids)' -d 'Blocker issue'
complete -c pearl -n '__pearl_using_subsubcommand dep rm' -l related -xa '(__pearl_complete_ids)' -d 'Related issue'
complete -c pearl -n '__pearl_using_subsubcommand dep rm' -l json -d 'Output as JSON'

complete -c pearl -n '__pearl_using_subsubcommand dep tree' -a '(__pearl_complete_ids)'
complete -c pearl -n '__pearl_using_subsubcommand dep tree' -l json -d 'Output as JSON'

# label subcommands
complete -c pearl -n '__pearl_using_subcommand label; and not __fish_seen_subcommand_from add rm' -a add -d 'Add label(s) to an issue'
complete -c pearl -n '__pearl_using_subcommand label; and not __fish_seen_subcommand_from add rm' -a rm -d 'Remove label(s) from an issue'

complete -c pearl -n '__pearl_using_subsubcommand label add' -a '(__pearl_complete_ids)'
complete -c pearl -n '__pearl_using_subsubcommand label add' -l json -d 'Output as JSON'

complete -c pearl -n '__pearl_using_subsubcommand label rm' -a '(__pearl_complete_ids)'
complete -c pearl -n '__pearl_using_subsubcommand label rm' -l json -d 'Output as JSON'
"##
}
