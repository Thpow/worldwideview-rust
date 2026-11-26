# Flood Assessment — Flood Hazard

WorldWideView Rust data-source package for `arcgis.3a37d4e67cc6.l0`.

ArcGIS FeatureServer layer 'Flood Hazard' from 'FloodAssessment'. Flood Assessment - previously set up by Frank Ouyang in AGOL.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3a37d4e67cc64d2da0409566e93a59a4
- Service: https://services-ap1.arcgis.com/NjDnGlEZKSqtp6VA/arcgis/rest/services/FloodAssessment/FeatureServer
- Layer: `Flood Hazard` (`esriGeometryPolygon`)
- Owner: `CPinnington@hinchinbrook.qld.gov.au_hinchinbrooksc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
