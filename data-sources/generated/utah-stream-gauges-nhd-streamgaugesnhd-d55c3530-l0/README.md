# Utah Stream Gauges NHD

WorldWideView Rust data-source package for `arcgis.d55c3530632a.l0`.

ArcGIS FeatureServer layer 'StreamGaugesNHD' from 'Utah Stream Gauges NHD'. The NHD is a national framework for assigning reach addresses to water-related entities, such as industrial discharges, drinking water supplies, fish habitat areas, wild and scenic rivers. Reach addresses establish the locations of these entities relative to one another within the NHD surface water drainage network, much like addresses on streets. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d55c3530632a44e3abf2fab8edf016a6
- Service: https://services1.arcgis.com/99lidPhWCzftIe9K/arcgis/rest/services/StreamGaugesNHD/FeatureServer
- Layer: `StreamGaugesNHD` (`esriGeometryPoint`)
- Owner: `UtahAGRC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
