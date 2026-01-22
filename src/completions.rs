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
    _pearl_complete_ids() {
        local completions
        completions=$(pearl _complete ids "$cur" -f bash 2>/dev/null)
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
                _pearl_complete_ids
            fi
            return 0
            ;;
        pearl__reopen)
            if [[ ${cur} == -* ]]; then
                opts="--json --help"
                COMPREPLY=($(compgen -W "${opts}" -- "${cur}"))
            else
                _pearl_complete_ids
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

_pearl_complete_ids() {
    local completions
    completions=("${(@f)$(pearl _complete ids "$words[CURRENT]" -f zsh 2>/dev/null)}")
    if [[ -n "$completions" ]]; then
        _describe -t ids 'issue ID' completions
    fi
}

_pearl() {
    local line state

    _arguments -C \
        "1: :->cmds" \
        "*::arg:->args"

    case "$state" in
        cmds)
            _values "pearl command" \
                "init[Initialize a new pearls repository]" \
                "create[Create a new issue]" \
                "show[Show issue details]" \
                "search[Search issues by title and description]" \
                "list[List issues]" \
                "update[Update an issue]" \
                "close[Close issue(s)]" \
                "reopen[Reopen a closed issue]" \
                "delete[Delete issue(s)]" \
                "ready[Show issues ready to work on]" \
                "blocked[Show blocked issues]" \
                "children[Show children of an issue]" \
                "dep[Manage dependencies]" \
                "label[Manage labels]" \
                "stats[Show statistics]" \
                "completions[Generate shell completions]"
            ;;
        args)
            case $line[1] in
                show)
                    _arguments \
                        '--json[Output as JSON]' \
                        '1:issue ID:_pearl_complete_ids'
                    ;;
                update)
                    _arguments \
                        '--title[New title]:title:' \
                        '-d[New description]:description:' \
                        '--description[New description]:description:' \
                        '-s[New status]:status:(open in_progress closed)' \
                        '--status[New status]:status:(open in_progress closed)' \
                        '-p[New priority]:priority:(0 1 2 3 4)' \
                        '--priority[New priority]:priority:(0 1 2 3 4)' \
                        '-t[New type]:type:(bug feature task epic)' \
                        '--type[New type]:type:(bug feature task epic)' \
                        '-a[New assignee]:assignee:' \
                        '--assignee[New assignee]:assignee:' \
                        '--clear-assignee[Clear assignee]' \
                        '--parent[New parent issue ID]:parent ID:_pearl_complete_ids' \
                        '--clear-parent[Clear parent]' \
                        '--json[Output as JSON]' \
                        '1:issue ID:_pearl_complete_ids'
                    ;;
                close)
                    _arguments \
                        '--json[Output as JSON]' \
                        '*:issue ID:_pearl_complete_ids'
                    ;;
                reopen)
                    _arguments \
                        '--json[Output as JSON]' \
                        '1:issue ID:_pearl_complete_ids'
                    ;;
                delete)
                    _arguments \
                        '-f[Force delete]' \
                        '--force[Force delete]' \
                        '--json[Output as JSON]' \
                        '*:issue ID:_pearl_complete_ids'
                    ;;
                children)
                    _arguments \
                        '-r[Show recursive tree]' \
                        '--recursive[Show recursive tree]' \
                        '--json[Output as JSON]' \
                        '1:issue ID:_pearl_complete_ids'
                    ;;
                create)
                    _arguments \
                        '-d[Description]:description:' \
                        '--description[Description]:description:' \
                        '-p[Priority]:priority:(0 1 2 3 4)' \
                        '--priority[Priority]:priority:(0 1 2 3 4)' \
                        '-t[Type]:type:(bug feature task epic)' \
                        '--type[Type]:type:(bug feature task epic)' \
                        '-a[Assignee]:assignee:' \
                        '--assignee[Assignee]:assignee:' \
                        '-l[Labels]:labels:' \
                        '--labels[Labels]:labels:' \
                        '--parent[Parent issue ID]:parent ID:_pearl_complete_ids' \
                        '--blocked-by[Blocker issue ID]:blocker ID:_pearl_complete_ids' \
                        '--json[Output as JSON]' \
                        '1:title:'
                    ;;
                list)
                    _arguments \
                        '-s[Filter by status]:status:(open in_progress closed)' \
                        '--status[Filter by status]:status:(open in_progress closed)' \
                        '-p[Filter by priority]:priority:(0 1 2 3 4)' \
                        '--priority[Filter by priority]:priority:(0 1 2 3 4)' \
                        '-t[Filter by type]:type:(bug feature task epic)' \
                        '--type[Filter by type]:type:(bug feature task epic)' \
                        '-a[Filter by assignee]:assignee:' \
                        '--assignee[Filter by assignee]:assignee:' \
                        '-l[Filter by label]:label:' \
                        '--label[Filter by label]:label:' \
                        '--parent[Show children of this issue]:parent ID:_pearl_complete_ids' \
                        '--roots[Show only root issues]' \
                        '--json[Output as JSON]'
                    ;;
                search)
                    _arguments \
                        '--json[Output as JSON]' \
                        '1:query:'
                    ;;
                ready)
                    _arguments \
                        '-l[Maximum results]:limit:' \
                        '--limit[Maximum results]:limit:' \
                        '-p[Filter by priority]:priority:(0 1 2 3 4)' \
                        '--priority[Filter by priority]:priority:(0 1 2 3 4)' \
                        '-a[Filter by assignee]:assignee:' \
                        '--assignee[Filter by assignee]:assignee:' \
                        '--json[Output as JSON]'
                    ;;
                blocked)
                    _arguments '--json[Output as JSON]'
                    ;;
                stats)
                    _arguments '--json[Output as JSON]'
                    ;;
                dep)
                    _arguments -C \
                        "1: :->subcmd" \
                        "*::arg:->subargs"
                    case "$state" in
                        subcmd)
                            _values "dep subcommand" \
                                "add[Add a dependency]" \
                                "rm[Remove a dependency]" \
                                "tree[Show dependency tree]"
                            ;;
                        subargs)
                            case $line[1] in
                                add|rm)
                                    _arguments \
                                        '--blocked-by[Blocker issue]:blocker ID:_pearl_complete_ids' \
                                        '--related[Related issue]:related ID:_pearl_complete_ids' \
                                        '--json[Output as JSON]' \
                                        '1:issue ID:_pearl_complete_ids'
                                    ;;
                                tree)
                                    _arguments \
                                        '--json[Output as JSON]' \
                                        '1:issue ID:_pearl_complete_ids'
                                    ;;
                            esac
                            ;;
                    esac
                    ;;
                label)
                    _arguments -C \
                        "1: :->subcmd" \
                        "*::arg:->subargs"
                    case "$state" in
                        subcmd)
                            _values "label subcommand" \
                                "add[Add label(s) to an issue]" \
                                "rm[Remove label(s) from an issue]"
                            ;;
                        subargs)
                            case $line[1] in
                                add|rm)
                                    _arguments \
                                        '--json[Output as JSON]' \
                                        '1:issue ID:_pearl_complete_ids' \
                                        '*:labels:'
                                    ;;
                            esac
                            ;;
                    esac
                    ;;
                completions)
                    _arguments '1:shell:(bash zsh fish)'
                    ;;
            esac
            ;;
    esac
}

_pearl "$@"
"##
}

/// Generate Fish completion script with dynamic ID completion
pub fn generate_fish() -> &'static str {
    r##"# Fish completion for pearl

function __pearl_complete_ids
    pearl _complete ids (commandline -ct) -f fish 2>/dev/null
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

# close command - ID completion
complete -c pearl -n '__pearl_using_subcommand close' -a '(__pearl_complete_ids)'
complete -c pearl -n '__pearl_using_subcommand close' -l json -d 'Output as JSON'

# reopen command - ID completion
complete -c pearl -n '__pearl_using_subcommand reopen' -a '(__pearl_complete_ids)'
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
