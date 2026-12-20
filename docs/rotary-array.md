# Rotary array — brief for the next session

Owner request, 2026-12-20: build the solid-state rotary-speaker idea into Seatlock so a design can be shaped, priced, graphed, and heard.

This file is the build brief. The product rules it adds are also in `README.md` section 2.7. The paste that starts the session is in `docs/new-chat.md` (**Build the rotary array**).

Read `README.md` sections 1 to 4, 7, 10, and 12, then `STATUS.md`, then the newest handoff in `COMS.md`, before changing code.

## What the owner asked for

Seatlock should be able to try the technique described in the University of Nottingham engineering report *The Solid-State “Rotary” Speaker* (Wolstenholme and Pérez-Cota, JAES 74(9):681–687, 2026, DOI 10.17743/jaes.2026.0285):

- Several drivers sit on faces around a cabinet and face outward.
- One input is sent to every driver.
- A smooth amplitude window walks around the ring, so the loud direction turns.
- The drivers do not move. Any phase motion at the listener comes from the different paths the sound takes, and from the room.

The lab’s job is to show what that cabinet would do and what it would cost, before anyone builds it. Seatlock stays a hi-fi design lab. This is an extra experiment inside it.

## What this is not

Do not present the result as a Leslie speaker, and do not claim the idea is new. Roland Revo cabinets (1975) and Moon Amplification’s electronically orbited cabinets already moved a signal around several speakers. The Nottingham paper is a proof of concept with 2.5 inch drivers. Its own discussion says the sources do not move continuously, so Doppler is incomplete, and that the authors are not trying to copy a Leslie.

The page and the fidelity label must say, in plain language:

- The drivers stay still.
- The turning comes from fading the level from driver to driver.
- Pitch shift from a moving source is not modeled.
- The sound depends on where the listener sits.
- The ordinary hi-fi score does not judge the rotating sound.

## What to build

Build one thin path end to end. A later session can widen it.

### 1. Cabinet and drivers

The owner must be able to open an example design and see a cabinet with drivers on faces around it, each facing outward.

The built-in `prism` shape extrudes the front outline backward, so its side faces point left, right, up, and down. That is the wrong ring for a cabinet whose drivers face around the room. Add a shape, or an orientation of an existing shape, whose mounting faces stand around a vertical axis. An imported mesh is acceptable only if the example can be opened without the owner drawing it by hand.

Use sourced catalog drivers only. The Dayton ND65-4 is about 64 mm across and is the closest catalog part to the paper’s 2.5 inch drivers. Confirm from the catalog record opened in that session that the driver fits the face, the cut-out, and the depth. If it does not fit, pick another sourced driver that does, and say why. Do not invent a driver, a price, or a mounting size.

Eight drivers is the target, matching the paper. If eight sourced drivers cannot fit the cabinet the printer or the shape can make, use the largest even ring that does fit, and say so on the page. Play already follows up to 16 drivers.

Each driver needs its own amplifier channel. Price the drivers, the cabinet, and enough sourced amplifier channels and DSP for that count. If the catalog has no board with eight channels, price the boards that are in the catalog, opened in that session, and say what is missing. Do not invent a price.

### 2. The turning signal

Add a design setting, off by default, so every existing speaker stays as it is.

When it is on:

- The same input goes to each driver in the ring.
- Each driver has a gain that changes with time.
- The windows overlap, and they walk around the ring in order.
- A speed control sets how long one turn takes. Offer at least a slow speed and a fast speed. The paper’s piano demos used about 100, 200, and 300 turns per minute. Those are enough starting choices. A continuous speed control is better if it stays simple.
- Direction can stay one way for the first slice. Say which way it turns.

Use a smooth window. The paper used a half-Blackman fade. The paper also disagrees with itself about overlap: one figure says two drivers are sounding, and the implementation text says four. Pick one overlap, write it in the README, and check it. Do not copy the paper’s sample rate, chip, or amplifier boards. Seatlock already has its own chain.

Do not add an electronic pitch shifter or a Leslie model. The point of this experiment is the Nottingham method: level windows only, with the interference left to the paths around the cabinet.

### 3. Hearing it

Listen mode must play the turning gains. A fixed impulse for each driver, from that driver’s amplifier voltage to the listening position, is the right acoustic path: the driver’s place and facing do not change. What must change, sample by sample or at least smoothly inside each audio block, is the gain on that driver’s channel before the impulse is applied.

The current real-time kernel can stage a channel gain and apply it at a block edge. That is too coarse for a turn of a few times a second. The rotating gain belongs in the playback path, and a check must show the level moving from one driver channel to the next.

When the design has a room, keep the room estimate. Drivers facing away must still be heard. Label the room as the existing estimate.

The page needs a plain switch, something like “Turn the sound around the cabinet,” plus the speed. The owner should be able to hear the same design with the turning off and on.

### 4. Graphs, score, and cost

A frequency graph assumes a steady speaker. While the sound is turning, do not draw one frozen curve and call it the response.

- With turning off, or with every ring driver at the same fixed level, the usual graphs, correction, and hi-fi score still run. Label that this is the cabinet with the turning stopped.
- With turning on, show cost, the driver levels over one turn, and a short note of what the model left out. Do not let auto EQ or the optimizer treat the rotating sound as a hi-fi speaker that failed its flatness target.
- Correction may still run on the turning-off case.

Cost stays on screen for the rotating design, because eight drivers and eight channels are the expensive part of this idea.

### 5. Example, page, and checks

- Add an example design the page can open, with the ring, the sourced drivers, and the turning setting.
- Show the cabinet in the 3D view with the drivers on their faces.
- Add automated checks for: windows in order, overlap as specified, gains never negative, one full turn returning to the start, listen-path level moving from channel to channel, and the fidelity label naming the missing moving-source pitch shift.
- Existing speakers must still pass their checks with the new setting absent or off.
- If the page changed, verify in the browser: open the example, see the drivers around the cabinet, switch turning on and off, change speed, and confirm cost is shown. A single screenshot is not enough.

## Order of work

1. Read the files named at the top of this brief. Run the project checks before changing anything.
2. Write the README “as built” lines only for what you actually finish, in the same commit as the code.
3. Build the ring cabinet and example first, with turning still off, so the shape, fit, cost, and 3D view can be checked.
4. Add the turning gains to the design, the playback path, and the page.
5. Add the graphs rule, the labels, and the checks.
6. Update `STATUS.md`, the wiki articles for any part whose structure changed, and `COMS.md`. Commit and push.

If the session cannot finish the whole path, stop at a working slice and say plainly what the owner can do and what is still missing. A cabinet that can be seen and priced, with turning not yet audible, is a honest partial result. A page switch that does not change the sound is not.

## Done when

The owner can open the example, see drivers facing out around the cabinet, read the cost, turn the rotating sound on, hear the level walk around the drivers, and read the limits: still drivers, no moving-source pitch shift, and a sound that depends on listening position.
