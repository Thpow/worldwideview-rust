# Border 2 Fire — Fires

WorldWideView Rust data-source package for `arcgis.53d7d163b0a0.l0`.

ArcGIS FeatureServer layer 'Fires' from 'Border 2 Fire'. Polygon feature encompassing the extent of the border 2 fire near the United States-Mexico border in San Diego. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=53d7d163b0a047868641d99f9e43289c
- Service: https://services1.arcgis.com/SIYkiqjmENweC50g/arcgis/rest/services/Border_2_Fire/FeatureServer
- Layer: `Fires` (`esriGeometryPolygon`)
- Owner: `iliermann0527_SDSUGeo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
