# GMF Drone Mapping — Team2 GCP

WorldWideView Rust data-source package for `arcgis.a166c6fafa2f.l0`.

ArcGIS FeatureServer layer 'Team2_GCP' from 'GMF Drone Mapping_WFL1'. GCP and CP points for Green Mountain Falls Drone mapping. Spring 2022

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a166c6fafa2f4060a9f61b1862b59f1b
- Service: https://services3.arcgis.com/b2QfyupaTyXpQw25/arcgis/rest/services/GMF_Drone_Mapping_WFL1/FeatureServer
- Layer: `Team2_GCP` (`esriGeometryPoint`)
- Owner: `abigailclark18`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
