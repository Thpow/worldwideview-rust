# sewer p — Sewer Network Structures

WorldWideView Rust data-source package for `arcgis.2b5fb7daadb1.l0`.

ArcGIS FeatureServer layer 'Sewer Network Structures' from 'sewer_p'. Municipal sewer infrastructure layers for the City of San Angelo, including sewer structures, manholes, pressurized mains, and gravity mains.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2b5fb7daadb145078b9f9c78c01384b3
- Service: https://services7.arcgis.com/FMMKUgitF67uKfgb/arcgis/rest/services/sewer_p/FeatureServer
- Layer: `Sewer Network Structures` (`esriGeometryPoint`)
- Owner: `COSAGISDivision`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
