# Tsunami Evacuation Zone (Open Data User)

WorldWideView Rust data-source package for `arcgis.3fb25ea90d24.l0`.

ArcGIS FeatureServer layer 'Tsunami Evacuation Zone' from 'Tsunami Evacuation Zone'. Tsunami evacuation zones for the Auckland coastline.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3fb25ea90d24498b98571f8e84328987
- Service: https://services1.arcgis.com/n4yPwebTjJCmXB6W/arcgis/rest/services/Tsunami_Evacuation_Zone/FeatureServer
- Layer: `Tsunami Evacuation Zone` (`esriGeometryPolygon`)
- Owner: `OpenDataUser`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
