# Traceability Matrix

Feature → requirement → story → verification. Update in the same change that alters the PRD or the backlog. A CI check should fail when a story ID in `BACKLOG.md` is absent here, or when an FR has no story.

## 1. Features

| Feature | Requirements | Stories | Verification |
|---|---|---|---|
| F-001 Chrome discovery | FR-001 | 0201, 0202, 0203 | Fixture tests on `Local State` |
| F-002 Profile management | FR-003, FR-004 | 0204, 0205, 0206 | Integration; manual login-preservation |
| F-003 Provider management | FR-002, FR-005 | 0204, 0702 | Unit |
| F-004 Quota tracking (manual) | FR-006, FR-009, FR-010, FR-011 | 0710, 0709, 0711, 0803 | Domain tests; reminder and sleep tests |
| F-004b Automatic detection | FR-007, FR-008 | 0702, 0705, 0706, 0707, 0708 | Per-provider fixtures and metrics |
| F-005 Extension and native messaging | FR-012 to FR-015 | 0151, 0701, 0703, 0703b, 0704a, 0704b | Protocol integration; clean-VM install |
| F-006 Projects | FR-016 to FR-019 | 0301 to 0306, 0407 | DB integration; trigger tests |
| F-007 Sprints | FR-020 to FR-022 | 0401, 0402, 0403b | Domain tests |
| F-008 Tasks | FR-023, FR-026 | 0403, 0403c, 0406, 0407 | DB integration |
| F-009 List and Kanban | FR-024, FR-025 | 0404, 0405 | Component and E2E |
| F-010 Manual sessions | FR-027, FR-028, FR-030 | 0501, 0503, 0503b, 0504 | Fake-clock and recovery tests |
| F-011 Simultaneous sessions | FR-029 | 0502, 0506 | Unique-index test |
| F-012 Session history | FR-031, FR-032 | 0505, 0507 | Stats fixtures including DST |
| F-013 Notifications | FR-010, FR-053 | 0803 | Installed-build manual test |
| F-014 System tray | FR-049 to FR-052 | 0801, 0802 | E2E; restart manual test |
| F-015 Command palette | FR-046, FR-047 | 0804 | Component and E2E |
| F-016 Quick Capture | FR-042 to FR-045 | 0806 | E2E (Scenario F) |
| F-017 Git | FR-033 to FR-037 | 0601 to 0607 | Porcelain fixtures; unchanged-repo test |
| F-018 Automatic backups | FR-058, FR-060, FR-061 | 0901, 0902, 0903 | Integrity and restore tests |
| F-019 Import/export | FR-062 | 0904 | Version-mismatch; untrusted-import tests |
| F-020 Themes | FR-054 | 0003, 0808 | Contrast and visual checks |
| F-021 Statistics | FR-032, FR-038 to FR-041 | 0507, 0807 | Unit |
| F-022 Global shortcuts | FR-048 | 0805 | Manual; collision tests |
| F-023 Startup with Windows | FR-054 | 0905 | Manual |
| F-024 Diagnostics and logging | FR-063, FR-068 | 0107, 0110 | Rotation and redaction; manual |
| F-025 Onboarding | FR-064 | 0210 | Manual on clean VM |
| F-026 Handoff context | FR-065 | 0306b | Snapshot tests |
| F-027 Activity feed | FR-066 | 0507b | Unit; retention job test |

## 2. Requirements to stories (reverse lookup)

| FR | Stories | | FR | Stories |
|---|---|---|---|---|
| FR-001 | 0201–0203 | | FR-036 | 0606 |
| FR-002 | 0204 | | FR-037 | 0607 |
| FR-003 | 0205 | | FR-038 | 0807 |
| FR-004 | 0206 | | FR-039 | 0807 |
| FR-005 | 0702 | | FR-040 | 0506, 0807 |
| FR-006 | 0711 | | FR-041 | 0807 |
| FR-007 | 0702, 0705–0707 | | FR-042 | 0806 |
| FR-008 | 0702, 0708 | | FR-043 | 0806 |
| FR-009 | 0709, 0710 | | FR-044 | 0806 |
| FR-010 | 0709, 0803 | | FR-045 | 0806 |
| FR-011 | 0710 | | FR-046 | 0804 |
| FR-012 | 0701 | | FR-047 | 0804 |
| FR-013 | 0703, 0703b | | FR-048 | 0805 |
| FR-014 | 0704a, 0704b | | FR-049 | 0801 |
| FR-015 | 0701, 0907 | | FR-050 | 0801 |
| FR-016 | 0302 | | FR-051 | 0802 |
| FR-017 | 0304, 0501, 0106 | | FR-052 | 0802 |
| FR-018 | 0305 | | FR-053 | 0803 |
| FR-019 | 0306 | | FR-054 | 0003, 0010, 0808, 0905 |
| FR-020 | 0401 | | FR-055 | 0201, 0202, 0204 |
| FR-021 | 0403b | | FR-056 | 0803 |
| FR-022 | 0403b | | FR-057 | 0601, 0605, 0606 |
| FR-023 | 0403, 0403c | | FR-058 | 0901 |
| FR-024 | 0404 | | FR-059 | 0101–0104, 0106 |
| FR-025 | 0405 | | FR-060 | 0901, 0902 |
| FR-026 | 0407 | | FR-061 | 0903 |
| FR-027 | 0501 | | FR-062 | 0904 |
| FR-028 | 0504 | | FR-063 | 0110 |
| FR-029 | 0502, 0106 | | FR-064 | 0210 |
| FR-030 | 0503, 0503b | | FR-065 | 0306b |
| FR-031 | 0505 | | FR-066 | 0507b |
| FR-032 | 0507 | | FR-067 | 0406, 0504 |
| FR-033 | 0602 | | FR-068 | 0107 |
| FR-034 | 0603, 0604 | | FR-069 | 0908 |
| FR-035 | 0605 | | | |

## 3. Gaps closed from the review

| Gap | Resolution |
|---|---|
| Sprint overview and retrospective had no story | US-0403b |
| Labels had no story | US-0403c |
| Language and date/time settings undecided | US-0010 |
| Periodic Git refresh not covered | US-0605 |
| Git read-only guarantee unverified | US-0607 |
| Navigation shortcuts missing from palette story | US-0804 |
| Activity feed undefined | FR-066, US-0507b |
| Host-to-desktop IPC and offline queue missing | US-0703b |
| Pairing too coarse | US-0704a, US-0704b |
| Crash recovery prompt undecided | US-0503b |
| Diagnostics and logging missing | US-0107, US-0110 |
| Handoff context missing | US-0306b |
| Onboarding missing | US-0210 |
| Schema invariants unproven | US-0106 |
| Early extension prototype unscheduled | US-0151 (Sprint 1.5) |

## 4. Still open

| Item | Where decided |
|---|---|
| Localization beyond English | DEC-013 |
| Auto-update | DEC-014 |
| Code signing | DEC-012 |
| Extension distribution channel | Spike 0 (S1) |
