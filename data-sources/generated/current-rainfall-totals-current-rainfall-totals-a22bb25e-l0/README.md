# Current_Rainfall_Totals: Current Rainfall Totals

WorldWideView Rust data-source package for `arcgis.a22bb25e996c.l0`.

ArcGIS FeatureServer layer 'Current Rainfall Totals' from 'Current_Rainfall_Totals'. Near real time rainfall accumulations. The data provided by the ALERT telemetry system is automatically updated every 8 to 12 minutes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a22bb25e996c4a2bb67fff04e1fdaf57
- Service: https://www.ocgis.com/arcpub/rest/services/Environmental_Resources/Current_Rainfall_Totals/FeatureServer
- Layer: `Current Rainfall Totals` (`esriGeometryPoint`)
- Owner: `ktalexan`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
