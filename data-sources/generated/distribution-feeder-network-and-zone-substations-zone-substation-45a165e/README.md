# distribution feeder network and zone substations — zone substation

WorldWideView Rust data-source package for `arcgis.45a165ecd0aa.l1`.

ArcGIS FeatureServer layer 'zone substation' from 'distribution feeder network and zone substations'. data of the overhead and underground locations of the electricity feeder network (including both distribution and sub-transmission) and zone substations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=45a165ecd0aa432484bedf1e9de9cf9d
- Service: https://services6.arcgis.com/8RWEO35G1ALMME0I/arcgis/rest/services/distribution_feeder_network_and_zone_substations/FeatureServer
- Layer: `zone substation` (`esriGeometryPoint`)
- Owner: `VectorMaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
