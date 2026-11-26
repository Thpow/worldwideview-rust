# CadNSDI Montana Public Land Survey System — Montana PLSS Point

WorldWideView Rust data-source package for `arcgis.1ac4252d900a.l0`.

ArcGIS FeatureServer layer 'Montana PLSS Point' from 'Deprecated: CadNSDI Montana Public Land Survey System'. These data depict the Public Land Survey System (PLSS) for the state of Montana.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1ac4252d900a4543869c29f46581e4fc
- Service: https://services.arcgis.com/qnjIrwR8z5Izc0ij/arcgis/rest/services/CadNSDI_Montana_Public_Land_Survey_System/FeatureServer
- Layer: `Montana PLSS Point` (`esriGeometryPoint`)
- Owner: `MontanaStateLibrary`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
