# Vessel Sewage Pumpouts

WorldWideView Rust data-source package for `arcgis.3a865e3c128c.l0`.

ArcGIS FeatureServer layer 'Vessel_Sewage_Pumpouts' from 'Vessel Sewage Pumpouts'. Boaters should use available pump-out services as shown in this dataset – otherwise, ensure they are in open waters.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3a865e3c128c4a40b2fd5c110d51e513
- Service: https://services7.arcgis.com/yHbO69mL1QTGCPQG/arcgis/rest/services/Vessel_Sewage_Pumpouts/FeatureServer
- Layer: `Vessel_Sewage_Pumpouts` (`esriGeometryPoint`)
- Owner: `psf_salishsea`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
