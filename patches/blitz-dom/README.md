# Downstream Blitz DOM

This is the published `blitz-dom` 0.2.4 source and assets from upstream revision
`0a77560e59440d3c6b5f14b673b9c722a08a3d4c`. See the bundled MIT and Apache-2.0
license files and the [upstream repository](https://github.com/DioxusLabs/blitz).
VeloxPDF enables SVG and system fonts through its dependency features.

The downstream table code keeps the HTML tree intact and resolves table items
to explicit Taffy grid tracks. It uses one active span end per occupied column.
Table construction is bounded to 256 columns, 16,000 rows including caption
tracks, and 2,000,000 grid slots per table. Applications can call
`BaseDocument::table_limits_exceeded()` after layout construction.

Row and row-group boxes appear as table-relative layout children. Their DOM
parents still identify row membership. This also lets a print paginator
identify repeating headers without reconstructing table layout.
