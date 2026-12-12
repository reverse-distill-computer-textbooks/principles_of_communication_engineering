# Principles of Communication Engineering: study guide

Original chapter notes for **John M. Wozencraft and Irwin Mark Jacobs, Wiley, 1965** (LCCN 65016429). Start with the [reading path and labs](start.md) or the [chapter index](CHAPTERS.md).

## Edition and scope

[Waveland’s licensed reprint](https://www.waveland.com/browse.php?t=390) (ISBN 9780881335545) verifies the sequence and topics of all eight chapters and 39 numbered sections. The [1965 catalog record](https://openlibrary.org/books/OL5945042M/Principles_of_communication_engineering) identifies the original edition; the [printed contents preview](https://www.scribd.com/doc/264949901/principles-of-communication-engineering-john-m-wozencraft-irwin-mark-jacobs-pdf) confirms the early structure through §5.3 and appendices 2A, 3A and 4A. Companion notes for the later identified appendices are labelled as such: a complete list of later appendices and unnumbered subtopics could not be verified from the available first-edition front matter. This guide covers the numbered sections; it is not a facsimile or a solutions manual.

## Read locally

From the repo root, run `python3 -m http.server 8000` and open [http://localhost:8000](http://localhost:8000). The HTML reader uses pinned CDN packages to render Markdown and highlight source. Markdown and code remain readable directly in GitHub without those packages. Intended [GitHub Pages URL](https://reverse-distill-computer-textbooks.github.io/principles_of_communication_engineering/) (not deployed from this private repo).

## Run the labs

Python 3.10+ and a rustc toolchain supporting edition 2021 suffice; the examples use no runtime dependencies outside their standard libraries.

```sh
python3 examples/python/vector_map.py
python3 examples/python/erasure_block.py
python3 -m unittest discover -s tests -v

for lab in vector_map erasure_block; do
  rustc --edition=2021 "examples/rust/$lab.rs" -o "/tmp/$lab-demo"
  "/tmp/$lab-demo"
  rustc --edition=2021 --test "examples/rust/$lab.rs" -o "/tmp/$lab-test"
  "/tmp/$lab-test"
done
```

The MAP lab compares whitened decisions against an explicit covariance inverse in 2,904 cases. The erasure lab compares 1,088 observations with exact rational likelihoods and separately checks 84 cases within the minimum-distance guarantee. All fixtures are synthetic and run offline.

The [MIT license](LICENSE) covers original material here, not the Wiley textbook or third-party packages. The publisher and authors do not endorse this companion.
