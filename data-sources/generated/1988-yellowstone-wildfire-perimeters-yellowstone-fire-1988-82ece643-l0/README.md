# 1988 Yellowstone Wildfire Perimeters — yellowstone fire 1988 (schoench msugis)

WorldWideView Rust data-source package for `arcgis.82ece643da67.l0`.

ArcGIS FeatureServer layer 'yellowstone_fire_1988' from '1988 Yellowstone Wildfire Perimeters'. In 1988, Yellowstone National Park saw 51 wildfires (9 human caused, 42 lightning triggered) occur within the park. Approximately 63 percent of the park burned and about $120 million (USD) was spent fighting the fires.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=82ece643da674e9b9537d352e9e2c2d7
- Service: https://services4.arcgis.com/3Gy6zyvWSR2Q8akX/arcgis/rest/services/yellowstone_fire_1988/FeatureServer
- Layer: `yellowstone_fire_1988` (`esriGeometryPolygon`)
- Owner: `schoench_msugis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
