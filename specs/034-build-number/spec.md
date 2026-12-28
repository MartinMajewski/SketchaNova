# Feature Specification: Show the build number

**Feature Branch**: `034-build-number`

**Created**: 2026-12-28

**Status**: Implemented. The user approved the merge on 2026-12-28. The user approved this document on 2026-12-28, with the UTC format.

**Input**: User description (2026-12-28), with a screenshot of the free right end of the menu bar:

> I want a build number showing in the "about" section and, if space is available, trailing on the main menu strip!
>
> It should show VERSIONNUMBER-BUILDNUMBER with the BUILDNUMBER incrementing on every build until a new VERSIONNUMBER is set, after which the BUILDNUMBER resets to 0.
>
> For the first time this change applies to any project, you can start with BUILDNUMBER = 1.
>
> This should be a rule for all projects, therefore, you need to write it down in SecondBrain.

**User decision** (2026-12-28), after the first draft with a counter: "To avoid collisions, let the BUILDNUMBER be a timestamp of the build start time". This decision replaces the counter, the start value 1 and the reset to 0.

## Terms

- The **build number** is the start time of the build in Coordinated Universal Time (UTC), in the format `YYYYMMDDHHMMSS`. The glossary gets this term.
- The **build label** is the text `VERSION-BUILD`, for example `0.1.0-20261228104500`.

## User Scenarios & Testing

### User Story 1 - Identify the build (Priority: P1)

The user reads the build label in the application and knows which build is open.

**Independent Test**: Build and start the application. Read the label in the menu bar and in About. Change a source file, build again and read the new number.

**Acceptance Scenarios**:

1. **Given** a build that started on 2026-12-28 at 10:45:00 UTC, **When** the user opens About, **Then** it shows "Version 0.1.0-20261228104500".
2. **Given** a build, **When** a source changes and the user builds again in any worktree, **Then** the new application shows a larger build number.
3. **Given** sufficient space, **When** the user looks at the menu bar, **Then** the build label is at the right end.
4. **Given** insufficient space, **When** the user looks at the menu bar, **Then** the label is not visible, and all menus stay in position.

### Edge Cases

- **No source change**: Cargo makes no new application. The number stays the same.
- **Change of the time zone or of daylight saving time**: the sequence stays correct, because the number uses UTC.
- **Two builds in the same second**: they get the same number. This is accepted.

## Requirements

### Functional Requirements

- **FR-001**: Each build that makes a new application MUST get its start time as the build number.
- **FR-002**: The build number MUST use UTC and the format `YYYYMMDDHHMMSS`. A later build thus has a larger number.
- **FR-003**: A build MUST NOT change a tracked file or keep a counter.
- **FR-004**: About MUST show "Version" and the build label.
- **FR-005**: The menu bar MUST show the build label at the right end if the space is sufficient. If not, it MUST NOT show the label.
- **FR-006**: The label in the menu bar MUST be less prominent than the menu titles. It MUST NOT react to a click.
- **FR-007**: The version in `Cargo.toml` and in the project file MUST NOT contain the build number.

### Changes to earlier specifications

- Specification 003, FR-011: the version in About includes the build number.
- Specification 003, FR-002: the menu bar also shows the build label.

## Success Criteria

- **SC-001**: Builds that start in different seconds show different build labels, also from different worktrees and computers.
- **SC-002**: The user can read the build label without a click in a window with the standard size.

## Assumptions

- The build label is a display text. In Semantic Versioning, `0.1.0-20261228104500` is a pre-release of `0.1.0`. Do not use the label where a tool compares versions.
