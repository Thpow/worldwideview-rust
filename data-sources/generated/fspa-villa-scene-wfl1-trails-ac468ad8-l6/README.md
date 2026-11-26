# FSPA Villa Scene — Trails

WorldWideView Rust data-source package for `arcgis.ac468ad86502.l6`.

ArcGIS FeatureServer layer 'Trails' from 'FSPA Villa Scene_WFL1'. This layer provides a broad overview of the FSPA Villa property, highlighting key land use zones, natural features, and built environments to support stewardship planning and community engagement.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ac468ad865024058bbb52f528664691a
- Service: https://services3.arcgis.com/I88u8wDux7Kis2GZ/arcgis/rest/services/FSPA_Villa_Scene_WFL1/FeatureServer
- Layer: `Trails` (`esriGeometryPolyline`)
- Owner: `burhansm2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
