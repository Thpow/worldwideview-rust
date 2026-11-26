# Civil War Battlefields

WorldWideView Rust data-source package for `arcgis.5aa6dbd38e29.l2`.

ArcGIS FeatureServer layer 'Civil_War_Battlefields' from 'Civil War Battlefields'. Explore the major battles of the American Civil War with is map layer by the American Battlefield Trust, which works to preserve endangered battlefields.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5aa6dbd38e2946ecac382c3090584ff8
- Service: https://services.arcgis.com/nzS0F0zdNLvs7nc8/arcgis/rest/services/Civil_War_Battlefields/FeatureServer
- Layer: `Civil_War_Battlefields` (`esriGeometryPoint`)
- Owner: `mm.atlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
