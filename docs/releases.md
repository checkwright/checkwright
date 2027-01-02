---
title: Releases
nav_order: 8
nav_children_key: release
---
<!-- subject: release-history -->

# Release notes

Every tagged release carries one dated note — the phase-B checklist the [upgrade contract](https://github.com/checkwright/checkwright/blob/master/installer/SPEC.md#the-upgrade-contract) names, its bump chosen by that file's [§Versioning](https://github.com/checkwright/checkwright/blob/master/installer/SPEC.md#versioning) criteria. The GitHub Release for each tag points at the same note.

The table reads every note for you, newest first. **Action on upgrade** says whether a clean upgrade may turn a gate red, leave a knob you set renamed or removed, or stop supporting a system you run on. Each column after it counts that section's entries, and a dash marks a note published before the section existed. The table is generated from the notes, so a note joins it by carrying its `release:` front-matter key.

<!-- release-table:begin -->

| Release | Date | Bump | Action on upgrade | New and tightened gates | Knob changes | Gate-authoring changes | Platforms | Behavior changes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [v0.116.0](posts/2027-01-02-checkwright-v0-116-0.md) | 2027-01-02 | minor | yes | 5 | 5 | 0 | 0 | 62 |
| [v0.115.0](posts/2026-12-29-checkwright-v0-115-0.md) | 2026-12-29 | minor | no | 0 | 1 | 0 | 0 | 7 |
| [v0.114.0](posts/2026-12-29-checkwright-v0-114-0.md) | 2026-12-29 | minor | no | 0 | 0 | 0 | 0 | 10 |
| [v0.113.0](posts/2026-12-28-checkwright-v0-113-0.md) | 2026-12-28 | minor | yes | 1 | 1 | 0 | 0 | 11 |
| [v0.112.0](posts/2026-12-28-checkwright-v0-112-0.md) | 2026-12-28 | minor | no | 0 | 0 | 0 | 0 | 5 |
| [v0.111.0](posts/2026-12-27-checkwright-v0-111-0.md) | 2026-12-27 | minor | yes | 1 | 3 | 0 | 0 | 12 |
| [v0.110.0](posts/2026-12-27-checkwright-v0-110-0.md) | 2026-12-27 | minor | yes | 10 | 9 | 0 | 0 | 18 |
| [v0.109.0](posts/2026-12-26-checkwright-v0-109-0.md) | 2026-12-26 | minor | yes | 1 | 3 | 0 | 0 | 18 |
| [v0.108.0](posts/2026-12-26-checkwright-v0-108-0.md) | 2026-12-26 | minor | yes | 14 | 0 | 1 | 0 | 23 |
| [v0.107.0](posts/2026-12-25-checkwright-v0-107-0.md) | 2026-12-25 | minor | yes | 4 | 5 | 0 | 0 | 11 |
| [v0.106.0](posts/2026-12-24-checkwright-v0-106-0.md) | 2026-12-24 | minor | yes | 5 | 2 | 0 | 0 | 9 |
| [v0.105.0](posts/2026-12-24-checkwright-v0-105-0.md) | 2026-12-24 | minor | yes | 3 | 7 | 0 | 0 | 12 |
| [v0.104.0](posts/2026-12-23-checkwright-v0-104-0.md) | 2026-12-23 | minor | yes | 7 | 8 | 1 | 0 | 21 |
| [v0.103.0](posts/2026-12-23-checkwright-v0-103-0.md) | 2026-12-23 | minor | yes | 2 | 2 | 0 | 0 | 12 |
| [v0.102.0](posts/2026-12-22-checkwright-v0-102-0.md) | 2026-12-22 | minor | yes | 1 | 0 | 0 | 0 | 4 |
| [v0.101.0](posts/2026-12-21-checkwright-v0-101-0.md) | 2026-12-21 | minor | yes | 2 | 2 | 0 | 0 | 8 |
| [v0.100.0](posts/2026-12-21-checkwright-v0-100-0.md) | 2026-12-21 | minor | yes | 3 | 10 | 0 | 0 | 10 |
| [v0.99.0](posts/2026-12-20-checkwright-v0-99-0.md) | 2026-12-20 | minor | no | 0 | 1 | 0 | 0 | 5 |
| [v0.98.0](posts/2026-12-20-checkwright-v0-98-0.md) | 2026-12-20 | minor | yes | 4 | 6 | 0 | 0 | 19 |
| [v0.97.0](posts/2026-12-20-checkwright-v0-97-0.md) | 2026-12-20 | minor | yes | 2 | 1 | 0 | 0 | 11 |
| [v0.96.0](posts/2026-12-19-checkwright-v0-96-0.md) | 2026-12-19 | minor | no | 0 | 0 | 0 | 0 | 1 |
| [v0.95.0](posts/2026-12-19-checkwright-v0-95-0.md) | 2026-12-19 | minor | no | 0 | 1 | 0 | 0 | 5 |
| [v0.94.0](posts/2026-12-19-checkwright-v0-94-0.md) | 2026-12-19 | minor | yes | 12 | 4 | 1 | 0 | 9 |
| [v0.93.0](posts/2026-12-18-checkwright-v0-93-0.md) | 2026-12-18 | minor | no | 0 | 1 | 0 | 0 | 7 |
| [v0.92.0](posts/2026-12-17-checkwright-v0-92-0.md) | 2026-12-17 | minor | no | 0 | 0 | 0 | 0 | 4 |
| [v0.91.0](posts/2026-12-17-checkwright-v0-91-0.md) | 2026-12-17 | minor | yes | 2 | 6 | 0 | 0 | 9 |
| [v0.90.0](posts/2026-12-17-checkwright-v0-90-0.md) | 2026-12-17 | minor | yes | 2 | 0 | 0 | 0 | 11 |
| [v0.89.0](posts/2026-12-16-checkwright-v0-89-0.md) | 2026-12-16 | minor | yes | 4 | 1 | 0 | 1 | 5 |
| [v0.88.0](posts/2026-12-15-checkwright-v0-88-0.md) | 2026-12-15 | minor | yes | 8 | 3 | 0 | 0 | 3 |
| [v0.87.0](posts/2026-12-15-checkwright-v0-87-0.md) | 2026-12-15 | minor | yes | 6 | 4 | 0 | 0 | 9 |
| [v0.86.0](posts/2026-12-14-checkwright-v0-86-0.md) | 2026-12-14 | minor | yes | 3 | 7 | 0 | 0 | 8 |
| [v0.85.0](posts/2026-12-14-checkwright-v0-85-0.md) | 2026-12-14 | minor | yes | 9 | 9 | 0 | 0 | 11 |
| [v0.84.0](posts/2026-12-13-checkwright-v0-84-0.md) | 2026-12-13 | minor | yes | 3 | 1 | 0 | 0 | 7 |
| [v0.83.0](posts/2026-12-13-checkwright-v0-83-0.md) | 2026-12-13 | minor | yes | 9 | 6 | 0 | 0 | 12 |
| [v0.82.0](posts/2026-12-12-checkwright-v0-82-0.md) | 2026-12-12 | minor | yes | 8 | 5 | 0 | 0 | 9 |
| [v0.81.0](posts/2026-12-12-checkwright-v0-81-0.md) | 2026-12-12 | minor | yes | 6 | 4 | 0 | 0 | 18 |
| [v0.80.0](posts/2026-12-11-checkwright-v0-80-0.md) | 2026-12-11 | minor | no | 0 | 2 | 0 | 0 | 10 |
| [v0.79.0](posts/2026-12-11-checkwright-v0-79-0.md) | 2026-12-11 | minor | yes | 5 | 5 | 0 | 0 | 6 |
| [v0.78.0](posts/2026-12-11-checkwright-v0-78-0.md) | 2026-12-11 | minor | yes | 6 | 3 | 0 | 0 | 2 |
| [v0.77.0](posts/2026-12-09-checkwright-v0-77-0.md) | 2026-12-09 | minor | no | 0 | 2 | 0 | 0 | 6 |
| [v0.76.0](posts/2026-12-09-checkwright-v0-76-0.md) | 2026-12-09 | minor | yes | 1 | 2 | 0 | 0 | 5 |
| [v0.75.0](posts/2026-12-08-checkwright-v0-75-0.md) | 2026-12-08 | minor | yes | 1 | 5 | 0 | 0 | 5 |
| [v0.74.0](posts/2026-12-08-checkwright-v0-74-0.md) | 2026-12-08 | minor | yes | 8 | 7 | 0 | 0 | 8 |
| [v0.73.0](posts/2026-12-07-checkwright-v0-73-0.md) | 2026-12-07 | minor | yes | 4 | 11 | 0 | 0 | 8 |
| [v0.72.0](posts/2026-12-06-checkwright-v0-72-0.md) | 2026-12-06 | minor | yes | 2 | 2 | 0 | 0 | 1 |
| [v0.71.0](posts/2026-12-06-checkwright-v0-71-0.md) | 2026-12-06 | minor | yes | 2 | 0 | 0 | 0 | 7 |
| [v0.70.0](posts/2026-12-05-checkwright-v0-70-0.md) | 2026-12-05 | minor | yes | 5 | 3 | 0 | 0 | 7 |
| [v0.69.0](posts/2026-12-05-checkwright-v0-69-0.md) | 2026-12-05 | minor | yes | 6 | 5 | 0 | 0 | 12 |
| [v0.68.0](posts/2026-12-04-checkwright-v0-68-0.md) | 2026-12-04 | minor | no | 0 | 2 | 0 | 0 | 11 |
| [v0.67.0](posts/2026-12-04-checkwright-v0-67-0.md) | 2026-12-04 | minor | yes | 1 | 0 | 0 | 0 | 9 |
| [v0.66.0](posts/2026-12-03-checkwright-v0-66-0.md) | 2026-12-03 | minor | yes | 6 | 12 | 0 | 0 | 10 |
| [v0.65.0](posts/2026-12-03-checkwright-v0-65-0.md) | 2026-12-03 | minor | yes | 5 | 16 | 0 | 0 | 18 |
| [v0.64.0](posts/2026-12-02-checkwright-v0-64-0.md) | 2026-12-02 | minor | yes | 9 | 10 | 2 | 0 | 12 |
| [v0.63.0](posts/2026-12-01-checkwright-v0-63-0.md) | 2026-12-01 | minor | yes | 4 | 1 | 0 | 0 | 5 |
| [v0.62.0](posts/2026-12-01-checkwright-v0-62-0.md) | 2026-12-01 | minor | yes | 7 | 0 | 0 | 0 | 3 |
| [v0.61.0](posts/2026-12-01-checkwright-v0-61-0.md) | 2026-12-01 | minor | yes | 4 | 2 | 0 | 0 | 8 |
| [v0.60.0](posts/2026-12-01-checkwright-v0-60-0.md) | 2026-12-01 | minor | yes | 3 | 4 | 0 | 0 | 3 |
| [v0.59.0](posts/2026-11-30-checkwright-v0-59-0.md) | 2026-11-30 | minor | no | 0 | 3 | 0 | 0 | 5 |
| [v0.58.0](posts/2026-11-30-checkwright-v0-58-0.md) | 2026-11-30 | minor | no | 0 | 2 | 0 | 0 | 4 |
| [v0.57.0](posts/2026-11-30-checkwright-v0-57-0.md) | 2026-11-30 | minor | yes | 1 | 0 | 0 | 0 | 5 |
| [v0.56.0](posts/2026-11-30-checkwright-v0-56-0.md) | 2026-11-30 | minor | yes | 2 | 2 | 0 | 0 | 4 |
| [v0.55.0](posts/2026-11-29-checkwright-v0-55-0.md) | 2026-11-29 | minor | yes | 1 | 0 | 0 | 0 | 0 |
| [v0.54.0](posts/2026-11-29-checkwright-v0-54-0.md) | 2026-11-29 | minor | yes | 2 | 1 | 0 | 0 | 1 |
| [v0.53.0](posts/2026-11-29-checkwright-v0-53-0.md) | 2026-11-29 | minor | yes | 2 | 0 | 0 | 0 | 2 |
| [v0.52.0](posts/2026-11-29-checkwright-v0-52-0.md) | 2026-11-29 | minor | no | 0 | 0 | 0 | 0 | 4 |
| [v0.51.0](posts/2026-11-29-checkwright-v0-51-0.md) | 2026-11-29 | minor | yes | 1 | 0 | 0 | 0 | 1 |
| [v0.50.0](posts/2026-11-29-checkwright-v0-50-0.md) | 2026-11-29 | minor | yes | 7 | 6 | 0 | 0 | 2 |
| [v0.49.0](posts/2026-11-28-checkwright-v0-49-0.md) | 2026-11-28 | minor | yes | 1 | 1 | 0 | 0 | 1 |
| [v0.48.0](posts/2026-11-28-checkwright-v0-48-0.md) | 2026-11-28 | minor | yes | 1 | 0 | 0 | 0 | 0 |
| [v0.47.0](posts/2026-11-28-checkwright-v0-47-0.md) | 2026-11-28 | minor | yes | 2 | 4 | 0 | 0 | 2 |
| [v0.46.0](posts/2026-11-28-checkwright-v0-46-0.md) | 2026-11-28 | minor | no | 0 | 0 | 0 | 0 | 5 |
| [v0.45.0](posts/2026-11-28-checkwright-v0-45-0.md) | 2026-11-28 | minor | no | 0 | 0 | 0 | 0 | 1 |
| [v0.44.0](posts/2026-11-28-checkwright-v0-44-0.md) | 2026-11-28 | minor | no | 0 | 0 | 0 | 0 | 3 |
| [v0.43.0](posts/2026-11-28-checkwright-v0-43-0.md) | 2026-11-28 | minor | no | 0 | 0 | 0 | 0 | 7 |
| [v0.42.0](posts/2026-11-27-checkwright-v0-42-0.md) | 2026-11-27 | minor | yes | 1 | 0 | 0 | 0 | 2 |
| [v0.41.0](posts/2026-11-27-checkwright-v0-41-0.md) | 2026-11-27 | minor | yes | 1 | 1 | 0 | 0 | 8 |
| [v0.40.0](posts/2026-11-26-checkwright-v0-40-0.md) | 2026-11-26 | minor | yes | 8 | 4 | 0 | 0 | 8 |
| [v0.39.0](posts/2026-11-26-checkwright-v0-39-0.md) | 2026-11-26 | minor | yes | 10 | 19 | 0 | 0 | 10 |
| [v0.38.0](posts/2026-11-25-checkwright-v0-38-0.md) | 2026-11-25 | minor | yes | 3 | 2 | 0 | 0 | 8 |
| [v0.37.0](posts/2026-11-24-checkwright-v0-37-0.md) | 2026-11-24 | minor | yes | 4 | 14 | 0 | 0 | 21 |
| [v0.36.0](posts/2026-11-14-checkwright-v0-36-0.md) | 2026-11-14 | minor | yes | 6 | 5 | 0 | 0 | 13 |
| [v0.35.0](posts/2026-10-25-checkwright-v0-35-0.md) | 2026-10-25 | minor | no | 0 | 0 | 0 | 0 | 5 |
| [v0.34.0](posts/2026-10-25-checkwright-v0-34-0.md) | 2026-10-25 | minor | no | 0 | 0 | 0 | 0 | 14 |
| [v0.33.0](posts/2026-10-24-checkwright-v0-33-0.md) | 2026-10-24 | minor | no | 0 | 0 | 0 | 0 | 2 |
| [v0.32.1](posts/2026-10-24-checkwright-v0-32-1.md) | 2026-10-24 | patch | no | 0 | 0 | 0 | 0 | 0 |
| [v0.32.0](posts/2026-10-23-checkwright-v0-32-0.md) | 2026-10-23 | minor | yes | 74 | 29 | 8 | 0 | 212 |
| [v0.31.0](posts/2026-09-30-checkwright-v0-31-0.md) | 2026-09-30 | minor | no | 0 | 0 | — | — | 8 |
| [v0.30.0](posts/2026-09-29-checkwright-v0-30-0.md) | 2026-09-29 | minor | yes | 5 | 0 | — | — | 8 |
| [v0.29.0](posts/2026-09-28-checkwright-v0-29-0.md) | 2026-09-28 | minor | yes | 3 | 0 | — | — | 7 |
| [v0.28.0](posts/2026-09-28-checkwright-v0-28-0.md) | 2026-09-28 | minor | yes | 1 | 0 | — | — | 2 |
| [v0.27.0](posts/2026-09-28-checkwright-v0-27-0.md) | 2026-09-28 | minor | yes | 5 | 0 | — | — | 16 |
| [v0.26.0](posts/2026-09-26-checkwright-v0-26-0.md) | 2026-09-26 | minor | yes | 166 | 13 | — | — | 303 |
| [v0.25.0](posts/2026-08-23-checkwright-v0-25-0.md) | 2026-08-23 | minor | yes | 5 | 0 | — | — | 5 |
| [v0.24.0](posts/2026-08-21-checkwright-v0-24-0.md) | 2026-08-21 | minor | yes | 6 | 1 | — | — | 13 |
| [v0.23.0](posts/2026-08-14-checkwright-v0-23-0.md) | 2026-08-14 | minor | yes | 26 | 0 | — | — | 9 |
| [v0.22.0](posts/2026-08-06-checkwright-v0-22-0.md) | 2026-08-06 | minor | yes | 12 | 0 | — | — | 18 |
| [v0.21.0](posts/2026-08-01-checkwright-v0-21-0.md) | 2026-08-01 | minor | yes | 2 | 0 | — | — | 4 |
| [v0.20.0](posts/2026-08-01-checkwright-v0-20-0.md) | 2026-08-01 | minor | no | 0 | 0 | — | — | 1 |
| [v0.19.0](posts/2026-07-31-checkwright-v0-19-0.md) | 2026-07-31 | minor | yes | 1 | 0 | — | — | 3 |
| [v0.18.0](posts/2026-07-31-checkwright-v0-18-0.md) | 2026-07-31 | minor | yes | 3 | 0 | — | — | 3 |
| [v0.17.0](posts/2026-07-27-checkwright-v0-17-0.md) | 2026-07-27 | minor | yes | 1 | 0 | — | — | 2 |
| [v0.16.0](posts/2026-07-26-checkwright-v0-16-0.md) | 2026-07-26 | minor | no | 0 | 0 | — | — | 5 |
| [v0.15.0](posts/2026-07-25-checkwright-v0-15-0.md) | 2026-07-25 | minor | yes | 1 | 0 | — | — | 6 |
| [v0.14.0](posts/2026-07-25-checkwright-v0-14-0.md) | 2026-07-25 | minor | no | 0 | 0 | — | — | 2 |
| [v0.13.0](posts/2026-07-22-checkwright-v0-13-0.md) | 2026-07-22 | minor | yes | 3 | 0 | — | — | 3 |
| [v0.12.0](posts/2026-07-22-checkwright-v0-12-0.md) | 2026-07-22 | minor | no | 0 | 0 | — | — | 3 |
| [v0.11.0](posts/2026-07-22-checkwright-v0-11-0.md) | 2026-07-22 | minor | no | 0 | 0 | — | — | 5 |
| [v0.10.0](posts/2026-07-20-checkwright-v0-10-0.md) | 2026-07-20 | minor | yes | 4 | 0 | — | — | 2 |
| [v0.9.0](posts/2026-07-19-checkwright-v0-9-0.md) | 2026-07-19 | minor | no | 0 | 0 | — | — | 3 |
| [v0.8.0](posts/2026-07-19-checkwright-v0-8-0.md) | 2026-07-19 | minor | no | 0 | 0 | — | — | 4 |
| [v0.7.0](posts/2026-07-19-checkwright-v0-7-0.md) | 2026-07-19 | minor | yes | 1 | 0 | — | — | 4 |
| [v0.6.0](posts/2026-07-18-checkwright-v0-6-0.md) | 2026-07-18 | minor | no | 0 | 0 | — | — | 3 |
| [v0.5.0](posts/2026-07-17-checkwright-v0-5-0.md) | 2026-07-17 | minor | yes | 1 | 0 | — | — | 2 |
| [v0.4.0](posts/2026-07-17-checkwright-v0-4-0.md) | 2026-07-17 | minor | yes | 1 | 0 | — | — | 2 |
| [v0.3.0](posts/2026-07-17-checkwright-v0-3-0.md) | 2026-07-17 | minor | no | 0 | 0 | — | — | 2 |
| [v0.2.0](posts/2026-07-17-checkwright-v0-2-0.md) | 2026-07-17 | minor | yes | 7 | 0 | — | — | 4 |
| [v0.1.0](posts/2026-07-14-checkwright-v0-1-0.md) | 2026-07-14 | — | no | 0 | 0 | — | — | 0 |

<!-- release-table:end -->
