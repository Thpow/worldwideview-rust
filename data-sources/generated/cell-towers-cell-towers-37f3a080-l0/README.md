# Cell Towers

WorldWideView Rust data-source package for `arcgis.37f3a080f2a5.l0`.

ArcGIS FeatureServer layer 'Cell_Towers' from 'Cell_Towers'. Cellular communication towers in Cumberland County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=37f3a080f2a54040ad652a9754640f46
- Service: https://services1.arcgis.com/ssJTvu2LI9qRE1oE/arcgis/rest/services/Cell_Towers/FeatureServer
- Layer: `Cell_Towers` (`esriGeometryPoint`)
- Owner: `CCGIS2025`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
