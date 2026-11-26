# Virginia Hurricane Evacuation Zones (2020 Update) — VA Hurricane Evac Zones 2020

WorldWideView Rust data-source package for `arcgis.223f40301a9a.l0`.

ArcGIS FeatureServer layer 'VA_Hurricane_Evac_Zones_2020' from 'Virginia Hurricane Evacuation Zones (2020 Update)'. This file represents hurricane evacuation scenario zones as provided to Atkins by the corresponding county in the Commonwealth of Virginia. These zones were updated in July 2020 by VDEM GIS.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=223f40301a9a42e58a76fcebcf32cf53
- Service: https://services3.arcgis.com/qVupYidwzMKkDQzr/arcgis/rest/services/Virginia_Evacuation_Zones_2020/FeatureServer
- Layer: `VA_Hurricane_Evac_Zones_2020` (`esriGeometryPolygon`)
- Owner: `gis.vdem`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
