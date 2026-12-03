<h1 align="center">PDF Forge Pro 5 - PDF Editing and Conversion Suite for Windows 10/11</h1>

<p align="center"><i>PDF Forge Pro 5 is a desktop application from the PDF Forge team for editing, converting, merging, splitting, and securing PDF files on Windows. It is aimed at office workers, administrators, and small teams who handle contracts, forms, scans, and reports every day and need one program that covers the whole document lifecycle.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-1f6feb?style=flat&labelColor=1f2328" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="PDF Forge Pro 5 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://pereiramei.github.io/pdf-forge-pro-5/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About PDF Forge Pro 5

PDF Forge Pro 5 is a PDF editing and conversion suite for Windows made by the PDF Forge project. Unlike lightweight viewers that only display documents, it lets you change the contents of a PDF directly, and unlike large enterprise platforms it runs entirely on your own PC without a subscription or an online account.

The program was built for the ordinary document work that piles up in offices: filling in government or HR forms, pulling text out of scanned pages, combining a dozen reports into one file, splitting a large packet for email, and blacking out sensitive information before a file leaves the building. It sits alongside your word processor and your PDF reader, handling the parts those programs leave out, such as form fields, OCR, batch operations, and permanent redaction. Files stay local, so nothing is uploaded to a third-party server during editing.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 version 1809 (64-bit) | Windows 11 22H2 or later |
| CPU | 1.8 GHz dual-core | 3.0 GHz quad-core or better |
| RAM | 4 GB | 8 GB or more |
| GPU or network | DirectX 11 capable GPU | Dedicated GPU; network not required |
| Storage | 2 GB free disk space | 10 GB free on an SSD for page caches |
| OCR languages | English language pack | Additional Tesseract language packs as needed |

## What It Does

* Edits text, images, and vector objects inside an existing PDF without converting the file to another format first.
* Fills, flattens, and saves interactive AcroForm and XFA form fields, including checkboxes and signature fields.
* Extracts searchable text from scanned pages using built-in OCR and writes the result as selectable text or a separate TXT file.
* Merges multiple PDFs into one document and splits a single file by page range, bookmark, or file size.
* Permanently removes sensitive content with redaction tools that delete the underlying text, not just the visible layer.
* Converts PDFs to Word, Excel, PowerPoint, image, and plain text formats, and converts those formats back into PDF.
* Batch-processes whole folders, applying the same stamp, watermark, header, footer, or protection setting to every file in a queue.

## Why It's Useful

A common problem with PDFs is that they look finished but are not. A form arrives with fields that need filling, or a contract has a typo on page three. Without a program that can edit the file in place, people print, scan, and re-email, losing quality every time. PDF Forge Pro 5 lets you fix the file where it stands.

Scanned documents are another everyday obstacle. A scan is just a picture of text, so searching or copying from it does nothing. OCR turns those pages into real text, which matters when you are hunting for a clause in a fifty-page agreement or copying figures into a spreadsheet.

Redaction is the one that keeps people out of trouble. Drawing a black box over a name in a PDF editor leaves the name in the file, and anyone with basic tools can pull it back out. The redaction tools in this program strip the content out for real, which is the difference between looking safe and being safe. Batch merge and split save the tedious half hour spent combining monthly reports or breaking a large submission into uploadable pieces.

## Getting Started

1. Download the PDF Forge Pro 5 installer from the releases page, run it, and accept the default install location unless you need a custom one.
2. Launch PDF Forge Pro 5 from the Start menu and choose your interface language on first run.
3. Open Settings > General and set the default Output folder to a location on your fastest drive, so merged and converted files land somewhere easy to find.
4. Open a PDF with File > Open, then try one meaningful action such as File > Export > Text to confirm OCR and conversion are working.
5. Check that the exported file appears in your chosen Output folder and opens correctly in your usual PDF reader.

## Common Tasks

**Fill in a job application form.** Open the PDF and switch to the Forms tab, then click each field and type or check your answer. Choose Flatten Form on save so the recipient sees your entries even without form support.

**Make a scanned contract searchable.** Open the scanned file, go to Tools > OCR, pick the document language, and press Run. The program adds a text layer and offers to save a searchable copy in your Output folder.

**Combine monthly reports into one PDF.** Use File > Batch > Merge, add the folder of reports, set the sort order to filename, and press Start. The combined file is written to the Output folder with the name you choose.

**Redact a client name before sharing.** Select the Redact tool, drag a box over each occurrence, then press Apply Redactions to remove the underlying text permanently. Save as a new file so the original stays intact.

## FAQ

### Does PDF Forge Pro 5 change the original file when I edit it?

Only if you save over it. The default save behavior writes a new copy to your Output folder, and the original stays untouched unless you explicitly choose Save or Save As over the source path.

### Can I fill forms that were created in another program?

Yes, as long as the PDF contains standard AcroForm or XFA fields. If a form was flattened at creation time, use the Type Text tool to place text manually over the printed fields.

### How accurate is the OCR on poor scans?

Accuracy depends on scan quality and resolution. Pages scanned at 300 dpi or higher in a straight orientation produce the best results, and you can review and correct the extracted text before saving.

### Can I run batch jobs overnight?

Yes. Batch queues process one file at a time and show progress in the Batch panel, and you can leave the machine running until the queue finishes. Make sure sleep mode is disabled in Windows power settings.

## Notes

PDF Forge Pro 5 is a product of the PDF Forge project. Windows is a trademark of Microsoft Corporation. Tesseract OCR is distributed under the Apache License 2.0. All other product names are the property of their respective owners.