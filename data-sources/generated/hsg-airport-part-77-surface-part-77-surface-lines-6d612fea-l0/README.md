# HSG Airport Part 77 Surface — Part 77 Surface Lines

WorldWideView Rust data-source package for `arcgis.6d612feaa39e.l0`.

ArcGIS FeatureServer layer 'Part 77 Surface Lines' from 'HSG Airport Part 77 Surface'. 14 CFR Part 77 lines and polygon surfaces for tracking obstructions and similar issues in HSG airspace.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6d612feaa39e4118a7cf97d251974145
- Service: https://services5.arcgis.com/pEpADGtGAxLth6gk/arcgis/rest/services/HSG_Airport_Part77/FeatureServer
- Layer: `Part 77 Surface Lines` (`esriGeometryPolyline`)
- Owner: `HSC_GIS_ADMIN`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
