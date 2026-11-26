# CA Lightning Data Public View — CA Lightning Data

WorldWideView Rust data-source package for `arcgis.2fa29c3ef25d.l0`.

ArcGIS FeatureServer layer 'CA_LightningData' from 'CA Lightning Data Public View'. Lighting Strikes Risk Analysis by Technosylva's Wildfire Analyst, Lighting Strike data originally from Earth Networks Total Lightning Network

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2fa29c3ef25d48c9b092ebb42254d669
- Service: https://services5.arcgis.com/bz1uwWPKUInZBK94/arcgis/rest/services/CA_Lightning_Data_Public_View/FeatureServer
- Layer: `CA_LightningData` (`esriGeometryPoint`)
- Owner: `ITS.CALFIRE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
