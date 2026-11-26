# Water Pumps (sappleton Education)

WorldWideView Rust data-source package for `arcgis.ac011058ebe5.l0`.

ArcGIS FeatureServer layer 'WaterPumps' from 'Water Pumps'. Water pumps in the Soho district of London, England, in 1854. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ac011058ebe54992ad2e533dbf41edf6
- Service: https://services2.arcgis.com/j80Jz20at6Bi0thr/arcgis/rest/services/WaterPumps/FeatureServer
- Layer: `WaterPumps` (`esriGeometryPoint`)
- Owner: `sappleton_Education`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
