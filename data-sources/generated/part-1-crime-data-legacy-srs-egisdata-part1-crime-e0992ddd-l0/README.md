# Part 1 Crime Data ( SRS) — egisdata.Part1 Crime

WorldWideView Rust data-source package for `arcgis.e0992dddbbf6.l0`.

ArcGIS FeatureServer layer 'egisdata.Part1_Crime' from 'Part 1 Crime Data (Legacy SRS)'. This dataset represents the location and characteristics of major (Part 1) crime against persons such as homicide, shooting, robbery, aggravated assault etc. within the City of Baltimore. Data is updated weekly. This dataset contains crime data up to 12/31/2024 under the Summary Reporting System (SRS). For more information, please click View Full D

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e0992dddbbf64231976d5d57763ec4f5
- Service: https://services1.arcgis.com/UWYHeuuJISiGmgXx/arcgis/rest/services/Part1_Crime_Beta/FeatureServer
- Layer: `egisdata.Part1_Crime` (`esriGeometryPoint`)
- Owner: `baltimore_city`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
