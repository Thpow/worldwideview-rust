# NHD Water Bodies — NHD Water Body

WorldWideView Rust data-source package for `arcgis.d2fc2753d6a3.l0`.

ArcGIS FeatureServer layer 'NHDWaterBody' from 'NHD Water Bodies'. The NHD is a national framework for assigning reach addresses to water-related entities, such as industrial discharges, drinking water supplies, fish habitat areas, wild and scenic rivers. Reach addresses establish the locations of these entities relative to one another within the NHD surface water drainage network, much like addresses on streets. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d2fc2753d6a3411c84212bf8fc981d4c
- Service: https://services2.arcgis.com/S8zMJrpz61FbvL5t/arcgis/rest/services/NHDWaterBody/FeatureServer
- Layer: `NHDWaterBody` (`esriGeometryPolygon`)
- Owner: `KingGeorge`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
