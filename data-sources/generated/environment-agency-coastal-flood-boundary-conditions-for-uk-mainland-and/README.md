# Environment Agency — CFB Confidence Int

WorldWideView Rust data-source package for `arcgis.60ea7fcb1c86.l0`.

ArcGIS FeatureServer layer 'CFB_Confidence_Intervals' from 'Environment Agency: Coastal flood boundary conditions for UK mainland and islands: design sea levels'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=60ea7fcb1c86416f9ca272dd3b7b5a27
- Service: https://services.arcgis.com/WQ9KVmV6xGGMnCiQ/arcgis/rest/services/Coastal_Design_Sea_Levels/FeatureServer
- Layer: `CFB_Confidence_Intervals` (`esriGeometryPoint`)
- Owner: `Esri_UK`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
