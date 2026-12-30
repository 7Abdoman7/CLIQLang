# Submitting CLIQ to JOSS, with a Zenodo DOI

`paper.md` and `paper.bib` are the paper for the [Journal of Open Source Software](https://joss.theoj.org).
The author, ORCID and affiliation are filled in, and `CITATION.cff` at the repository root
carries the same metadata for GitHub and Zenodo. The steps below need the author's own
accounts, so they are not automated.

## 0. Check eligibility first

JOSS asks that the repository has been **public for more than six months, with active
development over that period**, before submission
([submitting guide](https://joss.readthedocs.io/en/latest/submitting.html)). This repository's
history starts on 5 December 2026. If CLIQ's earlier (Java) history was public somewhere else,
link it in the submission form and the paper; otherwise the earliest submission date is about
**June 2027**. Keep developing in the open until then (issues, releases, a changelog), since
single-author projects are checked for signs of sustained, open development.

Steps 2 and 3 are done: CLIQ is archived on Zenodo with the concept DOI
[10.5281/zenodo.25117347](https://doi.org/10.5281/zenodo.25117347) (always the latest version).
Each new GitHub release gets its own version DOI. `README.md` and `CITATION.cff` keep the
concept DOI, so they need no change per release. The list below is maintained by
`scripts/release.sh doi` (see `RELEASING.md`); do not edit it by hand.

<!-- version-dois:start -->
- 2.2.0: [10.5281/zenodo.25117348](https://doi.org/10.5281/zenodo.25117348)
- 2.3.0: [10.5281/zenodo.25146601](https://doi.org/10.5281/zenodo.25146601)
- 2.4.0: [10.5281/zenodo.25544907](https://doi.org/10.5281/zenodo.25544907)
- 2.5.0: [10.5281/zenodo.25620467](https://doi.org/10.5281/zenodo.25620467)
- 2.6.0: [10.5281/zenodo.25791284](https://doi.org/10.5281/zenodo.25791284)
<!-- version-dois:end -->

## 1. Finish the draft

- Before submitting, add any real use of CLIQ (courses, students, projects, citations) to the
  *Research impact statement* in `paper.md`; JOSS weighs checkable evidence of use most.
- Build the PDF. The `JOSS paper draft` GitHub Action (`.github/workflows/paper.yml`) builds it
  on every push that touches `paper/`; download it from the run's *Artifacts* (`paper`).
  Locally, with Docker:

  ```bash
  docker run --rm -v "$PWD":/data -u "$(id -u):$(id -g)" openjournals/inara -o pdf paper/paper.md
  ```

## 2. Turn on Zenodo archiving (once)

1. Sign in at <https://zenodo.org> with GitHub (*Log in > Log in with GitHub*).
2. Open the account menu (top right) > *GitHub*, click *Sync now*, find `7Abdoman7/CLIQLang`,
   and flip its switch on.
3. Zenodo reads `CITATION.cff` for the title, author, ORCID, affiliation, license and keywords
   of each release.

## 3. Make a release

Zenodo archives a GitHub *release*, not a bare tag, and only releases made after step 2.
Push a new tag so the release workflow builds the binaries and publishes the release:

```bash
git checkout main && git pull
git tag -a v2.2.0 -m "CLIQ 2.2.0"
git push origin v2.2.0
```

Within a few minutes Zenodo mints a DOI for that version, plus a *concept* DOI that always
points to the latest version. Both are on the record page. Then:

- Add the concept DOI badge to `README.md` (Zenodo shows the Markdown for it on the record page).
- Add `doi: 10.5281/zenodo.NNNNNNN` (the concept DOI) to `CITATION.cff`.
- On the Zenodo record, check that the author is *Ahmed, Abdelrahman E.* with the ORCID and
  Alexandria University, and edit the record if not.

## 4. Submit (once eligible)

1. Go to <https://joss.theoj.org/papers/new> and sign in with GitHub.
2. Give the repository URL `https://github.com/7Abdoman7/CLIQLang`, branch `main`, the
   software version, and the path `paper/paper.md`; pick the closest subject track and paste
   the summary.
3. Answer the questions on funding, conflicts of interest and AI use the same way the paper does.
4. During review, fix what reviewers ask for on `main`: reply within about 2 weeks and finish
   changes within 4 to 6 weeks.
5. When the paper is accepted, make a new release, give the editor its Zenodo **version** DOI
   and version number, and make sure the Zenodo record's title and author list match the paper.
