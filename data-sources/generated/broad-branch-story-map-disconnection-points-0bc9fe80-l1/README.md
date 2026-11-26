# Broad Branch Story Map — Disconnection points

WorldWideView Rust data-source package for `arcgis.0bc9fe8059fd.l1`.

ArcGIS FeatureServer layer 'Disconnection_points' from 'Broad_Branch_Story_Map'. Broad Branch Story Map

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0bc9fe8059fd4d5aa45d334cf430a2b2
- Service: https://services2.arcgis.com/IykcWNZf84dIyVV3/arcgis/rest/services/Broad_Branch_Story_Map/FeatureServer
- Layer: `Disconnection_points` (`esriGeometryPoint`)
- Owner: `jspangler_Straughan`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
