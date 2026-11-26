# Power Plants — Non Renewables

WorldWideView Rust data-source package for `arcgis.b1f4113aa8eb.l0`.

ArcGIS FeatureServer layer 'NonRenewables' from 'Power Plants'. Global power plants by generation. Data from August 2024 release of Global Energy Monitor Integrated Power Tracker

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b1f4113aa8eb42e0b3c061b16a986236
- Service: https://services7.arcgis.com/iFGeGXTAJXnjq0YN/arcgis/rest/services/Global_Power_Plants_Aug24/FeatureServer
- Layer: `NonRenewables` (`esriGeometryPoint`)
- Owner: `mm.atlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
