<h1 align="center">Araxis Merge - File Comparison and Three-Way Merge Tool for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-166534?style=flat&labelColor=161b22" alt="Release v1.0"></p>

<p align="center"><i>Araxis Merge - file comparison, three-way merge, folder sync, byte-level diff, Windows diff tool</i></p>

<p align="center"><img src="./assets/cover.png" alt="Araxis Merge on Windows, reference page banner" width="100%"></p>

<h2 align="center">💾 Get Started on Windows</h2>

<p align="center">
  <a href="https://freerockbranch40.github.io/araxis-merge/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Araxis Merge

Araxis Merge is a file comparison and merge application from Araxis for the Windows desktop. It compares files and folders side by side, performs three-way merges across revisions, and shows byte-level differences. Developers and release engineers use it for code review, branch merging, and folder synchronization.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 1 GHz dual-core | 2 GHz quad-core or faster |
| RAM | 4 GB | 8 GB or more |
| Network | Not required for local compares | Network share access for folder sync |
| Storage | 250 MB free for installation | 500 MB free plus workspace for compared files |
| Input formats | Text, binary, image, Office, PDF | Same, with OCR and image comparison enabled |

## Recipes

### Recipe 1: Compare two source files side by side

Open two revisions of the same file and inspect line-level changes.

1. Launch Araxis Merge and choose **File > Compare**.
2. Set **First file** and **Second file** to the two versions you want to diff.
3. Pick a comparison type (text, binary, image, or Office) from the dropdown.
4. Click **Compare** and review highlighted additions, deletions, and changes in the two panes.

**Gotcha:** If lines appear identical but are flagged, enable **View > Show Whitespace** because trailing spaces and tab/space mixups trigger false positives.

### Recipe 2: Run a three-way merge across a branch

Combine changes from two branches into a common ancestor file.

1. Open **File > Three-Way Merge**.
2. Assign the **Common ancestor**, **First revision**, and **Second revision** files.
3. Step through each conflict with the next/previous conflict buttons.
4. Choose **Take First**, **Take Second**, or edit the merged pane manually.
5. Save the result to the target output file.

**Gotcha:** Saving before resolving every conflict marker leaves `<<<<<<<` and `>>>>>>>` blocks in the output, so verify the conflict counter reads zero first.

### Recipe 3: Diff two folders before a release

Compare a staging build folder against the previous release directory.

1. Choose **Folder > Compare** and select the two directories.
2. Set filter options to include or exclude file masks such as `*.dll` or `*.log`.
3. Run the comparison and sort results by status (identical, changed, only in one side).
4. Double-click any changed file to open its file-level diff.
5. Export the folder report via **File > Save As** for release notes.

**Gotcha:** Recursive subfolder comparison can be slow on network shares; copy both trees locally first if the scan stalls.

### Recipe 4: Synchronize two folders in one direction

Mirror a source directory to a destination while keeping a log of changes.

1. Open **Folder > Synchronize** and set **Source** and **Destination** paths.
2. Choose one-way mode (Source to Destination) and enable **Preview**.
3. Review the proposed copy, delete, and skip actions per file.
4. Deselect any files you want to preserve, then click **Synchronize**.
​
**Gotcha:** One-way sync deletes destination files missing from the source, so confirm the delete list before running on production folders.

### Recipe 5: Inspect byte-level differences in a binary

Find exactly which bytes differ between two firmware or DLL builds.

1. Open **File > Compare** and choose both binary files.
2. Select **Binary** as the comparison type and click **Compare**.
3. Switch to the hex view and use **Next Difference** to jump between offsets.
4. Note the byte offset, original value, and new value from the status bar.

**Gotcha:** Large binaries over a few hundred MB may take time to index; close other memory-heavy applications first.

### Recipe 6: Generate a patch file from a comparison

Produce a unified diff or HTML report for code review.

1. Complete a file or folder comparison.
2. Choose **File > Save As** and pick a report format (HTML, XML, or unified diff).
3. Select which panes and metadata to include in the output.
4. Save the report and attach it to your review ticket or commit message.

**Gotcha:** Unified diff output requires text comparison mode; switching the comparison to binary produces a different report structure.

## FAQ

### Does Araxis Merge handle three-way merges with more than two revisions?

Yes, it supports a common ancestor plus two revisions. For deeper histories, chain merges sequentially, resolving each conflict set before moving to the next pair.

### Can I compare files inside archives such as ZIP or JAR?

Araxis Merge can open many archive formats and compare their contents without extracting manually. Nested archives may need extraction first.

### How do I ignore whitespace or case differences during comparison?

Use the comparison options under **View > Options** or the Compare dialog to enable whitespace-insensitive and case-insensitive matching for text files.

### Does it integrate with version control tools like Git or SVN?
​
You can register Araxis Merge as an external diff and merge tool in Git, SVN, Mercurial, and Perforce via their config files. Set the tool path to the Araxis Merge executable with the appropriate arguments.

## Notes

Araxis Merge is a commercial product of Araxis. Windows is a trademark of Microsoft Corporation. Screenshots, menu names, and dialog labels may differ slightly between releases; consult the vendor documentation for the version you run.

<!-- m:44578be659 -->
