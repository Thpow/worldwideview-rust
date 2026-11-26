# Delaware Coastal Inundation 2017 2.0 — MHHW

WorldWideView Rust data-source package for `arcgis.66ad8e894846.l0`.

ArcGIS FeatureServer layer 'MHHW' from 'Delaware Coastal Inundation 2017 2.0'. LiDAR based 1-m DEM was used to develop new bathtub-model sea-level rise(SLR) coastal inundations maps for the State of Delaware.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=66ad8e894846415dbc4db09ecb836f23
- Service: https://enterprise.firstmap.delaware.gov/arcgis/rest/services/Environmental/DE_Coastal_Inundation_2017/FeatureServer
- Layer: `MHHW` (`esriGeometryPolygon`)
- Owner: `FirstMap@De`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
