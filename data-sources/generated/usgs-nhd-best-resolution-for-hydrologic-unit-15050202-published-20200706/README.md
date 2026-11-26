# NHD Point Event FC (rdavis azgeo)

WorldWideView Rust data-source package for `arcgis.65a294b7ab8d.l1`.

ArcGIS FeatureServer layer 'NHDPointEventFC' from 'USGS NHD Best Resolution for Hydrologic Unit 15050202 (published 20200706)'. The NHD is a national framework for assigning reach addresses to water-related entities, such as, drinking water supplies, fish habitat areas, wild and scenic rivers. This particular dataset covers the NRWG pilot project 15050202.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=65a294b7ab8d4e15bfb5b113794edcc6
- Service: https://services6.arcgis.com/clPWQMwZfdWn4MQZ/arcgis/rest/services/NHD_H_15050202_HU8_GDB/FeatureServer
- Layer: `NHDPointEventFC` (`esriGeometryPoint`)
- Owner: `rdavis_azgeo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
