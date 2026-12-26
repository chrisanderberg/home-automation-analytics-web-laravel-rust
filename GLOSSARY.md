# Model evaluation

- **Operator** — The person managing a home installation’s shared collection
  of controls, experiments and evidence. Everyone acting as the operator
  works with the same dataset and has the same authority.
- **Control** — A home automation behavior evaluated independently, such as
  living room evening lighting. It can involve several devices and has its own
  experiment, evidence and rankings. A new control starts with no models,
  the **All** condition and the **Default** evaluation variant.
- **Ready control** — An active **control** with at least one active **model**,
  **condition** and **evaluation variant**. Readiness describes configuration
  alone and gives no indication that an external system is sending **evidence**.
- **Incomplete control** — A control with no active model, no active condition
  or no active evaluation variant. It can remain in this state, but cannot
  receive evidence until a valid combination exists. Reports identify the
  missing definitions, and deleted defaults are never recreated automatically.
- **Definition lifecycle** — A control, model, condition or evaluation variant
  can be freely edited or deleted whenever no evidence remains in any of its
  combinations, including after resets. While evidence remains, names and
  descriptions can be corrected without changing meaning, but a change in
  meaning requires a new definition.
- **Identifier continuity** — Editing a control, model, condition or evaluation
  variant preserves its identifier. The operator coordinates changes in meaning
  with external systems. Deletion permanently retires the identifier, so a
  replacement receives a new one even if it reuses the name.
- **Control name** — A name unique across active and archived controls.
  Renaming a control immediately frees its former name for another control.
- **Control identifier** — The permanent reference used to associate incoming
  evidence with a control. Looking up a name yields its current holder’s
  identifier, which stays with that control even if the name is reused.
- **Archived control** — A control whose experiment accepts no new evidence
  but remains available for reports and CSV export. Reactivating it preserves
  the active or archived status of each model, condition and evaluation variant.
- **Experiment** — The ongoing evaluation of a control’s models across conditions
  and evaluation variants. It has no identity or start and end dates separate
  from the control.
- **Definition name** — A model, condition or evaluation variant name unique
  within its type and control, including archived definitions. Renaming a
  definition frees its previous name for reuse.
- **Definition metadata** — Operator-chosen names and optional descriptions
  for controls, models, conditions and evaluation variants. Ordinary household
  labels such as “Bedroom lighting” are expected. The operator keeps personal
  observations, credentials and sensitive household details out of this text.
- **Name matching** — Control, model, condition and evaluation variant names
  retain their capitalization for display, with surrounding whitespace removed
  and internal whitespace runs reduced to one space. Uniqueness and lookup
  use the same spacing rules and ignore capitalization.
- **Definition identifier** — A permanent reference to a model, condition or
  evaluation variant, discoverable by name within its type and control.
  Evidence uses this identifier, which stays with the definition across renames.
- **Experiment discovery** — How an external system finds a **control** and
  its models, conditions and evaluation variants by name and learns their
  permanent identifiers. Each entry retains its own archive status even when
  the control is archived.
- **Model** — A strategy defined and run by an external system for one control.
  Settings that affect behavior distinguish models, so lighting at sunset and
  lighting 15 minutes before sunset are distinct models.
- **Model definition** — The identity, name and description by which the
  operator identifies a strategy for analysis. The operator determines when
  a change in the external strategy alters its behavior.
- **Archived model** — A retired strategy retained with its historical evidence.
- **Condition** — A context the operator defines for one control, such as a
  weekday. The external system determines when it applies, and conditions
  with the same name on different controls have independent meanings.
- **Archived condition** — A retired context retained with its historical evidence.
- **All** — The initial condition created for each new control, intended to
  cover every observation. It follows the same rules as any other condition,
  and the external system supplies its evidence explicitly.
- **Overlapping conditions** — Contexts that apply at the same time to one
  control. Each receives the full applicable durations and transition counts,
  so adding their durations can overstate total observation time.
- **Evaluation variant** — A common standard for evaluating a control, defining
  when to observe and what counts as acceptable. The same criteria apply to
  every model–condition pair evaluated under that variant.
- **Evaluation variant definition** — The identity, name and description by
  which the operator identifies an evaluation standard. The external system
  applies the observation rules, classifies acceptability and supplies
  aggregate evidence for each variant.
- **Default** — The initial evaluation variant created for each new control.
  The external system determines its criteria, and it follows the same rules
  as any other variant.
- **Archived evaluation variant** — A retired evaluation standard that accepts
  no new evidence. Reports omit it from default selections but identify it as
  archived when explicitly selected for historical analysis or comparison.
- **Reactivation** — The return of an archived model, condition or evaluation
  variant to active use with its original meaning. New evidence accumulates
  alongside historical evidence, and the definition is eligible for current
  rankings again.
- **Valid combination** — An active model, condition and evaluation variant
  belonging to the same active control at the time evidence is submitted.
  No separate registration is needed. Unknown, archived or mismatched
  references cause rejection with an explanation, without redirecting or
  logging the evidence.
- **Evidence** — Total time in whole milliseconds in each binary acceptability
  state and whole-number counts of user-initiated transitions in each direction
  for one control, model, condition and variant.
- **Failure rate** — User-initiated transitions from acceptable to
  unacceptable divided by time held in the acceptable state.
- **Recovery rate** — User-initiated transitions from unacceptable to
  acceptable divided by time held in the unacceptable state.
- **Stationary acceptability** — The estimated long-run probability of the
  acceptable state, equal to the **recovery rate** divided by the sum of the
  **failure rate** and **recovery rate**. It is the sole ranking metric.
- **Observed acceptability** — Time held in the acceptable state divided by
  total holding time, defined whenever total holding time is positive.
- **Rankable pair** — A model–condition pair with positive holding time in
  both states and at least one transition in either direction for the variant.
  Zero failures yield a 100% estimate and zero recoveries yield a 0% estimate,
  each based on transitions observed in only one direction.
- **Default report** — A report covering all active models and conditions.
  It identifies archived exclusions, whose evidence remains available for
  historical analysis and CSV export.
- **Custom report** — A temporary report using the latest accumulated evidence
  for operator-selected models, conditions and evaluation variants. The
  selection can include archived definitions and omit active ones. Neither
  the selection nor a historical snapshot is stored by the application.
- **Report bookmark** — A reference to a report’s explicit selections and
  view preferences. Opening it uses current **evidence** and resolves the
  selected definitions by permanent identifier.
- **Control export** — A CSV of one control’s accumulated evidence across all
  active and archived definitions, independent of report selections. It includes
  one row per model–condition–variant combination with definition identifiers,
  names, archive status and all four evidence totals. Combinations without
  evidence have zero in all four totals. If no combinations exist, the CSV
  contains only the header.
  It excludes contribution identifiers, operational metadata and calculated
  statistics and rankings.
- **Report population** — All pairs formed from the selected models and
  conditions. Archive status affects only the default selection and never
  disqualifies a selected pair from ranking.
- **Sender** — An external system that classifies observations and aggregates
  measurements into **evidence contributions** for individual combinations.
- **Evidence contribution** — Exactly four nonnegative whole-number increments
  for one combination identified by permanent identifiers: two holding times
  in milliseconds and two transition counts, with at least one positive value.
  The analytics system adds each contribution to the running
  totals and discards the individual payload. Once recording is confirmed,
  the sender can discard the contribution without maintaining cumulative totals.
  Individual contributions cannot be edited or reversed.
- **Contribution identifier** — A globally unique, opaque reference that the
  sender generates at random for one contribution to exactly one combination.
  It contains no household information and stays the same across retries.
- **Contribution identifier registry** — The permanent, application-wide set
  of accepted identifiers, with no links to experiment definitions, evidence
  or payloads. Evidence resets leave it unchanged. Any reuse is rejected on
  the identifier alone, without comparing payloads or changing totals.
- **Contribution acceptance** — Recording a new identifier and adding the
  contribution to the totals succeed or fail together. A failed first attempt
  leaves the identifier available for retry. Concurrent attempts with the same
  identifier can add to the totals at most once.
- **Duplicate rejection** — Confirmation that a contribution identifier was
  already accepted, taking precedence over validation of the submitted values
  and combination, even after archival or deletion. A sender retrying the
  same contribution can stop retrying and discard its pending copy.
- **Partial contribution** — A contribution that increases any subset of the
  four totals independently, with an explicit zero for each unchanged total.
  Transitions can be reported before holding times or vice versa.
- **Evidence reset** — Clearing all four accumulated totals for one combination, even if
  the control or any definition is archived, without changing archive status
  or other combinations. Any intervening change to that combination’s
  **evidence** requires fresh review and confirmation, even if the totals
  return to the same values.
- **Delayed contribution** — Evidence collected before a reset but first
  accepted afterward. It counts toward the new totals because the reset
  clears only previously accepted evidence.
- **Evidence ownership** — Evidence belongs to the control, model, condition
  and evaluation variant together. Multiple external systems can contribute
  without source attribution. The operator is responsible for preventing
  duplicate or overlapping contributions across systems for the same combination.
- **Unrankable pair** — A selected pair with no **evidence** (all four totals
  zero) or insufficient **evidence** (a missing holding duration or no
  transitions despite some evidence). It remains visible with the reasons
  and has no numerical rank or effect on other ranks.
- **Global rank** — One plus the number of eligible pairs in the report
  population with a higher stationary acceptability for the same control
  and variant. Exact ties share a rank and leave a gap in subsequent ranks
  (1, 2, 2, 4), even when display rounding hides differences between scores.
- **Shared-population rank** — Rank recalculated on pairs eligible in both
  variants so that changes in the comparison group cannot move a pair.
- **Rank color** — Relative position at the midpoint of the places a rank
  occupies, measured from green (0) through yellow (0.5) to red (1).
  Divide the number of strictly better pairs plus half the number sharing
  this rank by the eligible count. Ranks 1, 1, 3, 3 give 0.25, 0.25,
  0.75, 0.75. Ranks 1, 1, 1, 4 give 0.375, 0.375, 0.375, 0.875.
  A sole pair or a completely tied population sits at yellow.
- **Comparison exclusion** — A selected pair that is unrankable under either
  variant remains visible with the reason for each affected variant. It has
  no shared-population rank on either side and no rank movement.
- **Baseline** — The **evaluation variant** used as the starting point for
  a comparison.
- **Alternative** — The distinct **evaluation variant** compared with the
  **baseline** for the same **control**.
- **Acceptability change** — **Stationary acceptability** under the
  **alternative** minus that under the **baseline**, in percentage points.
- **Rank movement** — A pair’s **shared-population rank** under the **baseline**
  minus its rank in that same population under the **alternative**. Positive
  values mean a climb (↑ 2 for +2), negative values a fall (↓ 2 for −2)
  and zero an unchanged rank (→ 0).
