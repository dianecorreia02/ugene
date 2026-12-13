<h1 align="center">Ugene - Bioinformatics Suite for Sequence Analysis on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-dc2626?style=flat&labelColor=161b22" alt="Release v1.0"></p>

<p align="center"><i>Ugene - DNA sequence alignment, phylogenetic trees, genome annotation viewer</i></p>

<p align="center"><img src="./assets/cover.png" alt="Ugene on Windows, reference page banner" width="100%"></p>

<h2 align="center">⬇️ Install on Windows 10/11</h2>

<p align="center">
  <a href="https://dianecorreia02.github.io/ugene/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Ugene

Ugene is a cross-platform bioinformatics desktop suite from Unipro that integrates multiple sequence alignment, phylogenetic tree construction, sequence editing, and genome annotation browsing into a single Windows application with a graphical workflow designer.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2 GHz | Quad-core 3 GHz or higher |
| RAM | 4 GB | 8 GB or more |
| GPU | OpenGL 2.0 capable | OpenGL 3.3 capable |
| Storage | 500 MB free space | 2 GB SSD free space |
| External tools | None for core features | MUSCLE, BLAST, MAFFT installed separately |

## Recipes

### Recipe 1: Align a set of DNA sequences with MUSCLE

Run a multiple sequence alignment on a FASTA file to compare several related sequences.

1. Open Ugene and choose File > Open to load your FASTA file into the Project view.
2. Select all sequences in the Project view, then go to Actions > Align > Align with MUSCLE.
3. In the MUSCLE dialog, pick the output file location and click OK to start the run.
4. Open the resulting alignment file and inspect conserved columns in the alignment editor.

**Gotcha:** MUSCLE must be present in the external tools path set under Settings > Preferences > External Tools, or the action stays greyed out.

### Recipe 2: Build a phylogenetic tree from an alignment

Convert a finished alignment into a neighbor-joining tree for a quick topology check.

1. With the alignment document active, open Actions > Phylogenetic Tree > Build Tree.
2. Select the Neighbor-Joining method and choose a distance model such as Jukes-Cantor.
3. Set the tree output file and run the job, then open the generated tree view.
4. Use the tree view toolbar to reroot, zoom, and export as Newick or SVG.

**Gotcha:** Building from an unaligned FASTA gives meaningless branch lengths, so always align first.

### Recipe 3: Open and browse a GenBank annotation file

Load a GenBank record to explore annotated features along the sequence.

1. Choose File > Open and select a .gb or .gbk file.
2. Switch to the Sequence View tab to see the annotated sequence map.
3. Click any feature arrow to jump to its location and read qualifiers in the annotations pane.
4. Use the zoom slider to expand dense regions and the search field to locate a feature by name.

**Gotcha:** Very large GenBank files from whole genomes may take a while to render the annotation map on first open.

### Recipe 4: Run a local BLAST search against a database

Query a nucleotide sequence against a local BLAST database you have prepared.

1. Open your query sequence, then go to Actions > BLAST > BLAST Search.
2. Select the BLASTn program and point the database field at your local database path.
3. Adjust the e-value threshold and max hits, then click Search.
4. Review hits in the results table and double-click a row to open the aligned subject region.

**Gotcha:** BLAST+ executables must be installed and referenced in the External Tools preferences, not only the database files.

### Recipe 5: Design PCR primers for a target region

Pick forward and reverse primers around a region of interest in a loaded sequence.

1. Open the sequence and select the target region on the sequence view.
2. Go to Actions > Primer > Primer Design and set the desired product size range.
3. Review the candidate primer table, checking melting temperature and dimer scores.
4. Export the chosen pair or send it directly to the sequence annotations.

**Gotcha:** Primer design on a raw unannotated sequence works fine, but double-check that you selected the correct strand direction.

### Recipe 6: Save and rerun a workflow in the Workflow Designer

Automate a repeated pipeline by building it once and rerunning with new inputs.

1. Open the Workflow Designer from the Tools menu and drag in readers, alignment, and tree-building elements.
2. Connect the ports so the FASTA reader feeds the aligner and the alignment feeds the tree builder.
3. Set each element's parameters, then save the workflow as a .uwl file.
4. Reopen the saved workflow, swap the input file, and click Run to execute the full chain.

**Gotcha:** Element names displayed on ports must match exact output labels, so reconnect after renaming any element.

## FAQ

### Can Ugene open SAM and BAM files from an aligner?

Yes, the built-in assembly browser loads SAM, BAM, and associated reference files for read mapping review, though indexing with samtools is recommended for large BAM files.

### Does Ugene include its own alignment algorithms?

It integrates third-party tools such as MUSCLE, MAFFT, and Clustal via the External Tools settings, and ships a simple built-in aligner for small sets.

### Can I export an alignment for use in other software?

Alignments export to FASTA, Clustal, and MSF formats, and tree views export to Newick and SVG, keeping results usable outside Ugene.
​
### How do I keep annotations when converting file formats?

Use File > Export and choose a format that carries feature annotations, such as GenBank or EMBL, rather than plain FASTA, which drops all annotation records.

## Notes
​
Ugene is developed by Unipro and distributed under the GPL version 2 license. Windows, GenBank, and BLAST are marks of their respective owners. External tools such as MUSCLE, MAFFT, and BLAST+ are installed and licensed separately by their maintainers.

<!-- m:3d1c40870c -->
