# What we want

Idea -> Deployed production code

Issues:
1. Security
2. Data integrity
3. Learning unknowns (is this a _good_ idea? is it _possible_?)
4. Bugs
5. Making changes without breaking existing function
6. Cost (Money, time: factor compute, memory, and storage)
7. Performance
8. Out dated code, comments and documentation
9. Change.
10. Complexity
11. Usability
12. Accessibility
13. External system integration

Solutions:
1. Human validation (is this what I even wanted? how much do i care about implementation details? when is it important that I provide input? making up for current AI deficiencies: **moving target**)
2. Automated tests (unit/integration/)
3. Backup/Restore data (append-only logs)
4. Performance regression monitoring
5. Shared code/libraries
6. Knowledge! (documentation/comments)
7. Taste?
8. Well defined interface
9. Types/compile-time validation
10. Attack vector analysis

All solutions cost something, and often at the expense of other solutions. Will change depending on project scale and how critical it is. If code is "free", the sliding scale changes dramatically though.

Current landscape skews heavily to local 'Plan-based' (Claude Max) AI usage. API access is ~10x cost. Stronger models allow for weaker frameworks/guard rails, but will likely always need (or appreciate) something.

The future possibilities:

- All chat based? (text/voice/images/video) What UIs do we actually need?
- 

# Commands
pe triage <id>
# list gh tickets -> open claude with prompt
pe work pl-23494
# 

# New idea process

1. Eng driven idea
  - Start with planning conversation
  - Move to epic
    - No implementation
  - Break down tasks
    - Research unknowns -> Feedback to incorporate into epic
    - Tests -> All good (new tests must be failing)/issue with description (roll back changes)
    - Implement -> All good (tests must be passing)/issue with description (roll back changes)
    - Simplify/Performance (do less work) -> All good (tests must be passing)/issue
    - Review -> All good (tests must be passing)/found issues -> create tasks
    - Repeat
2. External issue driven idea (Github issue)


Loop:
- Start with epic  
- Break down tasks
  - Research -> Feedback
  - Tests -> All good (tests must be failing)/issue with description (roll back changes)
  - Implement -> All good (tests must be passing)/issue with description (roll back changes)
  - Review -> All good (tests must be passing)/found issues -> create tasks
  - Repeat
