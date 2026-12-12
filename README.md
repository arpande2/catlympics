# The Catlympics

Four small Olympic events for cats, written in Rust with [macroquad](https://macroquad.rs) and played in the browser.

| Event | Goal | Controls |
| --- | --- | --- |
| Zoomie Dash | Sprint 100 m | Alternate Left/Right or A/D, or tap the two sides in turn |
| Long Pounce | Jump as far as you can | Press once for power, again for angle |
| Table Swipe | Knock things off the table, but not the fishbowls | Space, click or tap |
| Penalty Shootout | Score five kicks and save five | Press twice to aim; dive with Left, Space or Right, or tap a third of the screen |

Number keys 1 to 4 pick an event, Enter starts the championship, Left/Right changes your cat and Esc returns to the menu. **Dress up** picks a coat, hat and collar. Your look and best scores last until the page is closed.

## Put it on GitHub Pages

1. Create a new **public** repository on GitHub, for example `catlympics`, with a `main` branch.
2. Upload everything in this folder, **including the hidden `.github` folder**. From this folder:

   ```sh
   git init -b main
   git add .
   git commit -m "Add the Catlympics"
   git remote add origin https://github.com/YOUR-NAME/catlympics.git
   git push -u origin main
   ```

3. In the repository, open **Settings → Pages** and set **Source** to **GitHub Actions**.
4. Open the **Actions** tab, choose **Deploy to GitHub Pages** and click **Run workflow**.

When the run turns green, the game is at `https://YOUR-NAME.github.io/catlympics/`. Each later push to `main` publishes the new version.

If you upload through the GitHub website instead and `.github` gets left out, choose **Add file → Create new file**, name it `.github/workflows/pages.yml` and paste in that file's contents.

## Run it on your computer

```sh
cargo run --release        # desktop window
cargo test                 # game rules
```

For the browser version:

```sh
rustup target add wasm32-unknown-unknown
sh build-web.sh
python3 -m http.server -d dist 8000   # then open http://localhost:8000
```

## Where things are

- `src/logic.rs`: scoring, medal thresholds and physics, with tests
- `src/events/`: one file per event
- `src/draw.rs`: the cats and their coats
- `assets/`: pixel art for each coat, a four-pose run sheet (96 by 60 each), a three-pose swatting sheet (73 by 67 each), a three-pose pounce sheet (97 by 86 each) and a head icon
- `web/`: the HTML page and `gl.js`, the loader from the `miniquad` crate (MIT or Apache-2.0)
