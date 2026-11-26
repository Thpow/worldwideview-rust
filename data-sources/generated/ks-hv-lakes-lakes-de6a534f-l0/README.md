# KS HV Lakes

WorldWideView Rust data-source package for `arcgis.de6a534f36b8.l0`.

ArcGIS FeatureServer layer 'Lakes' from 'KS_HV_Lakes'. The NHD is a national framework for assigning reach addresses to water-related entities, such as industrial discharges, drinking water supplies, fish habitat areas, wild and scenic rivers. Reach addresses establish the locations of these entities relative to one another within the NHD surface water drainage network, much like addresses on streets. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=de6a534f36b84a86864663ea654f4c9c
- Service: https://services2.arcgis.com/NYSVwQ7Ci1T1U8La/arcgis/rest/services/KS_HV_Lakes/FeatureServer
- Layer: `Lakes` (`esriGeometryPolygon`)
- Owner: `HarveyGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
