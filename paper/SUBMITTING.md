# Submitting CLIQ to JOSS, with a Zenodo DOI

`paper.md` and `paper.bib` are a draft for the [Journal of Open Source Software](https://joss.theoj.org).
These steps need the author's own accounts, so they are not automated.

## 1. Finish the draft

- In `paper.md`, replace the ORCID and affiliation placeholders and write the
  *Research impact statement* (JOSS asks for concrete evidence of use: courses, users, citations).
- Check the *AI usage disclosure* section and make it accurate.
- Build the PDF locally to check it renders:

  ```bash
  docker run --rm -v "$PWD":/data -u "$(id -u):$(id -g)" openjournals/inara -o pdf paper/paper.md
  ```

  (Or add the `openjournals/openjournals-draft-action` GitHub Action, which uploads the PDF as a
  build artifact.)

## 2. Turn on Zenodo archiving (once)

1. Sign in at <https://zenodo.org> with GitHub.
2. Go to *Account > GitHub*, find `7Abdoman7/CLIQLang`, and flip the switch on.
3. Optional: add a `CITATION.cff` at the repository root so Zenodo and GitHub pick up the author
   name, ORCID and license. Minimal example (check the name split and fill the ORCID):

   ```yaml
   cff-version: 1.2.0
   title: "CLIQ"
   message: "If you use CLIQ, please cite it as below."
   type: software
   license: MIT
   repository-code: "https://github.com/7Abdoman7/CLIQLang"
   authors:
     - given-names: Abdelrahman
       family-names: Elsayed Ahmed
       orcid: "https://orcid.org/0000-0000-0000-0000"
   ```

## 3. Make a release

Zenodo archives a GitHub *release*, not a bare tag. Push a new tag (`v2.1.0` or similar) so the
release workflow builds the binaries and publishes the release; Zenodo then mints a DOI for that
version plus a "concept" DOI that always points to the latest version. Use the concept DOI in the
README badge, and the version DOI in JOSS.

## 4. Submit

1. Submit at <https://joss.theoj.org/papers/new> with the repository URL, branch `main` and the
   path `paper/paper.md`.
2. During review, fix what reviewers ask for on `main`.
3. When the editor asks for the archive, make a new release, give the editor the new Zenodo
   version DOI, and make sure the Zenodo record's title and author list match the paper.
