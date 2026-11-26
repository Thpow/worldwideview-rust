# 2011 Tohoku - Wave height — Epicentre

WorldWideView Rust data-source package for `arcgis.5ca8297b846c.l0`.

ArcGIS FeatureServer layer 'Epicentre' from '2011 Tohoku_WFL1 - Wave height - copy'. This map presents some effects of the 2011 Tohoku earthquake in terms of tsunami wave heights, causalities in affected prefectures, evacuation movement and the restricted area from nuclear power plant

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5ca8297b846c4721a73fd3a4afd9cae6
- Service: https://services5.arcgis.com/XqaKEQIgV03geG0E/arcgis/rest/services/2011_Tohoku_WFL1/FeatureServer
- Layer: `Epicentre` (`esriGeometryPoint`)
- Owner: `jshi02@wm.edu_wm_gis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
