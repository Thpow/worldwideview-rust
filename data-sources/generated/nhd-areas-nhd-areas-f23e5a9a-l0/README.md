# NHD Areas: NHD_Areas

WorldWideView Rust data-source package for `arcgis.f23e5a9a6571.l0`.

ArcGIS FeatureServer layer 'NHD_Areas' from 'NHD Areas'. The NHD is a national framework for assigning reach addresses to water-related entities, such as industrial discharges, drinking water supplies, fish habitat areas, wild and scenic rivers. Reach addresses establish the locations of these entities relative to one another within the NHD surface water drainage network, much like addresses on streets. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f23e5a9a657141a2afa3ee3ca2983897
- Service: https://services2.arcgis.com/S8zMJrpz61FbvL5t/arcgis/rest/services/NHD_Areas/FeatureServer
- Layer: `NHD_Areas` (`esriGeometryPolygon`)
- Owner: `KingGeorge`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
