#!/usr/bin/env python3
"""Redraws a Low Bell picture with an image model on fal.ai, keeping its
composition, for art/ai/trace.py to trace back into vector detail.

    FAL_KEY=... redraw.py <name>... [--out DIR]     (default ~/terse-notes/lowbell-fal)

Needs fal-client and Pillow (a venv) and a fal.ai key in FAL_KEY. For each
picture it writes <name>-input.png (the picture as story.py draws it on
paper, the init image) and <name>-ai.jpg (the redrawing, 1920 x 768).

How (chosen after trials on the key pictures, 2026-11):
  - model fal-ai/flux-general/image-to-image, strength 1.0 (the init image
    only seeds it: lower strengths kept the plain line drawing and added
    nothing), 28 steps, guidance 3.5, 2400 x 960 asked;
  - a ControlNet union (InstantX/FLUX.1-dev-Controlnet-Union) in canny
    mode, its control image the picture's own lines (light on black, 4 px
    a unit), conditioning 0.65 for the first 70% of the steps: the
    composition, the people and the things stay where they are, the model
    is free in the texture between the lines;
  - the prompt: a pen-and-ink line illustration in the manner of
    public-domain 19th-century masters (Gustave Dore's engravings,
    Whistler's and Homer's etchings of harbours and water), crisp lines,
    no wash, then the scene in a few sentences (PROMPTS below).
  Rejected: FLUX Kontext (beautiful engravings but it recomposes the
  scene: buildings, people and windows move), plain FLUX img2img (at 0.6
  it keeps the drawing and adds nothing; higher, it drifts).
"""

import argparse
import io
import os
import sys
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
LB = os.path.dirname(os.path.dirname(HERE))

PEN = ("A clean pen-and-ink illustration from a Victorian illustrated book, drawn in the manner of Gustave Dore's "
       "engravings and Whistler's harbour etchings: crisp, continuous black ink lines on plain white paper, no grey wash, "
       "no shading tone, no solid black fills, no smudges, no text. Firm outlines, then fine parallel hatching that follows the form, "
       "every stone course, slate, plank, rope, wave and fold of cloth drawn as a separate clean line. Night by a lake. ")
CHAMBER = ("Inside a stone bell tower: at left a big bronze bell hanging in a heavy oak frame with diagonal braces, its rope "
           "running down beside a post; walls of rough squared stone blocks; at right a wide window opening in the stone with "
           "a timber frame, looking out over a dark lake to low hills and a far shore; a stone sill along the bottom. ")
CROSS = ("Seen from the rowing seat of a small wooden rowing boat at night, looking back over the stern: the rower's two fists "
         "in coat cuffs on the oar grips at the bottom corners, the boat's planked sides and ribs converging to the transom, "
         "the oars out over the water; beyond the stern, on the horizon, ")
PROMPTS = {
    'bell_chamber': CHAMBER + "A few stars, no moon; an oil can on the sill.",
    'two_lights': CHAMBER + "On the far hill two bright lamps shine one above the other, one long road of reflected light on the water under them, and a small steamer on the lake.",
    'grounded': CHAMBER + "One bright lamp on the far shore, and a small steamer stopped and heeled over on rocks in the lake, its own small light still.",
    'dark_shore': CHAMBER + "The far shore entirely dark, no lights; only a small steamer's light far out on the water, turning back.",
    'one_small_light': CHAMBER + "The far shore dark but for one small faint light high on the hill; a small steamer turning back.",
    'tower_foot': "The ground floor of a stone church tower: flagstone floor, a coil of rope, a wooden ladder going up into the dark, the walls of squared stone; the door open on a lane where lamplight falls, a wedge of light across the floor.",
    'church_lane': "A narrow cobbled lane climbing between old stone houses with closed shutters and slate roofs to a church tower at the top; two oil lamps on iron brackets lighting pools on the cobbles; halfway up, a shop's lit window with a painted board.",
    'chandlery': "Inside a small ship chandlery: an old woman, her hair in a bun, in a man's jacket with the sleeves turned back, stands behind a long plank counter winding cord on a card; an oil lamp burns on the counter at left; wooden shelves of jars, tins, lamp glasses and coils of rope; a painted signboard over her head reading M. MARL, CHANDLER; a panelled door at left; a plank floor and a beamed ceiling.",
    'quay': "A stone harbour quay on a lake: at left a harbour office of squared stone blocks with a slate roof, a chimney and one lit window; a big man in a leather apron bent over rolling a cask toward stacked casks; two rowing boats hauled up on the quay; at right a wooden steamer moored along the quay, its planked hull, a mast with rigging, cargo under lashed canvas, a small wheelhouse, a lamp at bow and stern, a broad man in a knitted cap on its deck; the quay's stone coping; calm water with reflections in front; a low point of land beyond.",
    'ferry': "On the deck of a small wooden lake steamer: the rail across the picture with the far shore beyond, cargo lashed under canvas with ropes, a stubby mast; at right a wheelhouse with a chart on a table, a wheel and a swinging lamp; a broad man in a knitted cap at the lashings; a seasick deckhand draped over the rail.",
    'under_window': "The outside wall of a stone harbour office seen from the reeds at the water's edge: a lit window with a blind, on which falls the shadow of a square-shouldered man holding a pen; light falling down the stone wall onto the mud and the reeds; dark lake water at right.",
    'net_sheds': "Three tarred wooden net sheds below a stone quay, their doors propped open, fishing nets hanging inside in folds like curtains with cork floats; bales of fleece stacked under the eaves at right; the lake dim beyond.",
    'reed_bank': "Tall reeds and cattails standing in black water at a lake's edge, mud underfoot; up the bank a lit window throws a square of light on the reeds; open water to the right.",
    'west_water': CROSS + "a near harbour town, its church tower, houses and lit windows, their reflections in long roads on the calm water.",
    'the_teeth': CROSS + "a small distant town, and the water around the boat folding and curling over itself as if over shallow rocks.",
    'east_water': CROSS + "a far town reduced to a scatter of sparks around a dark tower, on wide still water.",
    'cairn': "A bare hilltop above a lake: at right a tall conical cairn of flat dry-laid stones with a small square niche in it; in the middle foreground a large flat slab of rock; below, the small roof of a lamp hut by the shore; across the water on the horizon a small town with a church tower and lit windows; stars; tufts of grass.",
    'missed_ten': "A lane at the foot of a stone church tower at night, the bell hanging still in the open belfry above; townspeople come out of their doors into the lane holding lanterns, looking up at the silent tower.",
    'caught': "A harbourmaster, square-shouldered in shirtsleeves and waistcoat, standing in his office doorway on a stone quay holding up a lamp and looking down at the reeds by the water where a small rowing boat lies.",
}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('names', nargs='+')
    ap.add_argument('--out', default=os.path.expanduser('~/terse-notes/lowbell-fal'))
    ap.add_argument('--seed', type=int, default=7)
    a = ap.parse_args()
    if not os.environ.get('FAL_KEY'):
        sys.exit('redraw.py: set FAL_KEY to a fal.ai key')
    import fal_client
    from PIL import Image
    sys.path.insert(0, LB)
    import story as S
    S.load([os.path.join(LB, 'story')])
    os.makedirs(a.out, exist_ok=True)
    W, H = 2400, 960
    for name in a.names:
        items, dark = S.collect_draw(name, set(), False, None, True, False)
        init_p = os.path.join(a.out, f'{name}-input.png')
        ctl_p = os.path.join(a.out, f'.{name}-control.png')
        S.draw_png(items, None, init_p, False, scale=2, paper=True)
        S.draw_png(items, None, ctl_p, False, scale=4, paper=False)
        init = Image.open(init_p).convert('RGB').resize((W, H), Image.LANCZOS)
        ctl = Image.open(ctl_p).convert('L').point(lambda v: 255 if v > 18 else 0).resize((W, H), Image.LANCZOS).convert('RGB')
        bi, bc = io.BytesIO(), io.BytesIO()
        init.save(bi, 'PNG')
        ctl.save(bc, 'PNG')
        os.remove(ctl_p)
        iu = fal_client.upload(bi.getvalue(), 'image/png')
        cu = fal_client.upload(bc.getvalue(), 'image/png')
        res = fal_client.subscribe('fal-ai/flux-general/image-to-image', arguments=dict(
            prompt=PEN + PROMPTS[name], image_url=iu, strength=1.0, image_size=dict(width=W, height=H),
            num_inference_steps=28, guidance_scale=3.5, seed=a.seed, output_format='png', enable_safety_checker=False,
            controlnet_unions=[dict(path='InstantX/FLUX.1-dev-Controlnet-Union', controls=[dict(
                control_image_url=cu, control_mode='canny', conditioning_scale=0.65, start_percentage=0, end_percentage=0.7)])]))
        data = urllib.request.urlopen(res['images'][0]['url']).read()
        Image.open(io.BytesIO(data)).convert('RGB').save(os.path.join(a.out, f'{name}-ai.jpg'), quality=90)
        print(f'redraw.py: {name}', file=sys.stderr)


if __name__ == '__main__':
    main()
