# Wetland Bank Monitoring Data — EPA Point

WorldWideView Rust data-source package for `arcgis.ba0d7a60af09.l2`.

ArcGIS FeatureServer layer 'EPA Point' from 'Wetland_Bank_Monitoring_Data'. Service contains data collected by wetland bank monitoring staff.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ba0d7a60af094654a0ee7ea112f72a56
- Service: https://services.arcgis.com/TgFxeQvjFimdfccF/arcgis/rest/services/Wetland_Bank_Monitoring_Data/FeatureServer
- Layer: `EPA Point` (`esriGeometryPoint`)
- Owner: `aaronspence`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
