# 14: Complete control report navigation and export access

**What to build:** Let an operator move between Experiment, Evidence, Rankings and Compare for the same control and export evidence from any of the latter three.

Blocked by: 02, 07

Status: resolved

Branch: `t3/control-navigation` from `feature/analytics-and-reporting` at `749500d8d976d9fed27085ed73e566ba74cfd93e`.

[Analytics and reporting](../spec.md)

User stories: 1, 20, 37, 41, 42

- [x] Make the four destinations consistent and accessible for active, incomplete and archived controls. Preserve control identity and archive labeling.
- [x] Offer the full download and spreadsheet warning on all three applicable views. Export fresh totals independently of report filters and generation time.
- [x] Verify desktop and mobile navigation, keyboard and touch, and downloads from each view, including a filtered or stale report and an archived control.

## Implementation and verification

Commit `828cccb78dc9d1a2d67c663010d81967ab097b3a` adds the shared control navigation and marks the current page. Experiment replaces the Back to control label in the app and trial guide. Rankings and Compare reuse EvidenceDownload and the existing full-control endpoint.

Chromium first failed to find the navigation on an incomplete control. The journey now follows direct links, waits for the selected page and verifies control identity. Both reports initially failed at the missing spreadsheet guidance. Rankings downloaded all four combinations including fresh Strict totals submitted after opening Default. Both archived report downloads matched the Evidence CSV. Existing filtered Evidence coverage passed.

`./setup --parallel` passed. Merging `feature/analytics-and-reporting` reported already up to date at the claimed base. `./verify full` passed in 348494 ms with formatting, Clippy, 94 Rust tests, TypeScript, frontend checks and build, keyboard and touch journeys at 1280×800 and 375×812, and 187 tooling tests.

## Integration

Independent CI passed full and Docker checks for
85a28c72c90da39aa57ea8319184d9edac6ae021 against
a097a75dcf2bc61e570555f6122804ef4b63fcfc.
Standards, Spec and CodeRabbit reported zero findings.
The review receipt passed before and after the feature fast-forward.
