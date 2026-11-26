# Texas Ports — Texas Ports GoM

WorldWideView Rust data-source package for `arcgis.b7ff1439c00f.l0`.

ArcGIS FeatureServer layer 'Texas_Ports_GoM' from 'Texas Ports'. Uploaded and maintained by the USACE Galveston District Operations Division, Waterways Management Section. Point feature web layer showing the location of port entities within the Galveston District. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b7ff1439c00f4677b11d7df8e4d588d9
- Service: https://services2.arcgis.com/Lyb3EnSIm9Hcc5Fv/arcgis/rest/services/TxPorts/FeatureServer
- Layer: `Texas_Ports_GoM` (`esriGeometryPoint`)
- Owner: `ceswg-od`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
