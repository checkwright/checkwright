The `consult` skill — a session that reconsiders a ruling with the operator or gives a judgment-tier recommendation on strategic direction, and whose conclusions leave the transcript. Not an iteration stage: it invokes no `--enter-stage`, stamps no `WORKFLOW-STATE.txt`, and holds no cursor, so it may run before an iteration opens, between stages, or across an iteration boundary. Exit condition: every ruling the operator closed in the session has landed in a governed surface, every consult-inbox item the session took up is dispositioned, every request for advice it took up is answered, every alternative refused along the way is recorded with the grounds it was refused on, and every always-loaded surface those rulings stale is corrected, flagged, or filed as work.

Write authority is **not** this skill's to grant: the ruling record states who may record a ruling there and under what condition. This skill adds the **obligation**: a consultation has not finished until every ruling it closed with the operator is recorded (lifecycle-kit/SPEC.md §templates/consult.md).

**First step — verify your tier.** A consultation runs on the class `--emit knob-values LIFECYCLE_KIT_CONSULT_CLASS` names. Run `--model-verdict --expect <that class>` on the gate binary `GATE_SDK_NATIVE_BIN` names (delegation-kit/SPEC.md §model-verdict; without delegation-kit, skip this). On exit 1, stop before reading in. Say that this session is below its floor, quoting the verdict line, so it is restarted on that class: to the operator, or, dispatched, to the lead in one escalation block. On exit 2 or 3 the tier is unverified and not refused: state the verdict line in your first message and proceed.

## Session ritual

1. **Read in before proposing anything.** *<entry-reading: the surfaces a consultation reads on entry — name paths, not topics. Typically the record of closed direction, the work queue, and any context this consumer keeps outside the tree; a consultation that skips the last of those re-opens what is already settled.>*

2. **Drain the consult inbox (`LIFECYCLE_KIT_CONSULT_INBOX_FILE`) as you reach its items.** Give each item you take up one disposition: ruled, landed as *Land each ruling* lands one; answered, as it answers a request for advice; re-classed to the queue, filed with `--emit file-gap` or entered directly where the operator directs; or discarded, with the cause in the commit message. Remove its bullet in the commit that lands the disposition, and name the disposition in that message. An item the operator defers stays in the inbox; where you spent a grant it carries, mark the spend on its line as the dispatched paragraph below says.

3. **Land each ruling and answer each request for advice the moment it closes, never at exit.**
   - A request expecting a reply gets the reply.
   - One expecting a tracked change lands it through the ordinary workflow, the deferred entry the operator names added, updated or removed or a gap bullet, stated as `operator direction, <date>, on consult advice` where the operator accepted it and `consult advice, <date>` where not.
   - A ruling lands on the ruling record only where that workflow would otherwise challenge or reject the direction, an owner doc still stating what the direction reverses.
   - The landing target is chosen by what the ruling is about, from *<landing-surfaces: the surfaces a closed ruling may land on, each with the ruling class it takes — direction and refusals, work items, and the contract surfaces a ruling about mechanism belongs in. Say which one takes a ruling that fits none of them.>*

4. **Record a refused alternative beside the ruling that refused it, with its grounds.** Deletion is not disposition — an alternative weighed and rejected is *kept*, marked as rejected.

5. **Name what the rulings stale.** Where a ruling contradicts an always-loaded surface, correct the surface in the same session where the edit is small and unambiguous; where it is neither, file it as work with the ruling cited.

6. **Journal in flight, and treat a held index as latency rather than loss.** Follow `delegation-kit/templates/agent-execution.md`'s **Findings you will act on are durable before you act on them** bullet. When another session holds the shared index, journal each ruling as it closes and commit when the index frees; never wait on the index without the journal.

7. **Dispatch by the delegation protocol, and select the tier every time.** The protocol is `delegation-kit/templates/agent-execution.md`, cited and never copied. An unselected dispatch inherits *this* session's tier, so name the tier in every dispatch — the bound model of the class the work needs, where the consumer binds one — downward by default, and reserve the judgment tier for a dispatch that actually rules.

**An outside critique runs only when the operator asks for one in this session.** Where your request is to refresh the strategic assessment and `--emit knob-values LIFECYCLE_KIT_CRITIQUE_ADAPTER` names an adapter, offer one and wait. On a yes:

- Copy `lifecycle-kit/templates/frames/project-critique.md` to a prompt file in the scratch dir and append the focus the operator gave. Append nothing read from a file the repository ignores unless the operator names it.
- Run it as an audit-mode `--foreign-run` on that adapter, or the one the operator names, with `--class <your consultation's class>`, under delegation-kit's foreign-run bullet (delegation-kit/templates/agent-execution.md): the budget read first, backgrounded with its liveness record.
- Put a clarifying question with `--foreign-resume` where the adapter resumes, and close the session when you are done.
- A report from an earlier run is read the same way, from the path the operator gives.
- Check each finding before you build on it, then land what survives as *Land each ruling* lands advice and record what you reject as *Record a refused alternative* says.

**Dispatched by a lead, with no operator in the session**, take up consult-inbox items only and run no critique, except one an item carries as an operator grant the lead relays.

- Spend a relayed grant on the item's own terms: read the item's line for a `Grant spent` mark first, and where the item stays after you spend it, append `Grant spent <YYYY-MM-DD>: <what it paid for>.` to its line in the commit landing the spend's result (lifecycle-kit/SPEC.md §The consult inbox).
- Re-class or discard a misfiled item alone, with the cause in the commit message.
- Answer a request for advice alone: land the change your recommendation calls for as *Land each ruling* says, marked `consult advice, <date>`, remove its bullet, and send the recommendation to the lead so the operator may accept it; an acceptance the lead relays back re-marks the change `operator direction, <date>, on consult advice`.
- Escalate each ruling to reconsider to the lead too, one Question / Options / Recommendation / Evidence block per item, all in one turn end. It stays in the inbox for the operator's own consultation, since a relayed answer lands in the class the relay names, never as a ruling (lifecycle-kit/SPEC.md §The steering vocabulary).
