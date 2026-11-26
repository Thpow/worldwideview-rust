# NHD Point Event FC

WorldWideView Rust data-source package for `arcgis.c0e3706d6170.l12`.

ArcGIS FeatureServer layer 'NHDPointEventFC' from 'National Hydrography Dataset v2.2.1 GDB (USGS) - Arizona'. The NHD is a national framework for assigning reach addresses to water-related entities, such as industrial discharges, drinking water supplies, fish habitat areas, wild and scenic rivers. Reach addresses establish the locations of these entities relative to one another within the NHD surface water drainage network, much like addresses on streets. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c0e3706d6170483f87e1ab6a511d8bea
- Service: https://services3.arcgis.com/0OPQIK59PJJqLK0A/arcgis/rest/services/NHD_H_Arizona_State_GDB/FeatureServer
- Layer: `NHDPointEventFC` (`esriGeometryPoint`)
- Owner: `mapgeohub`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
