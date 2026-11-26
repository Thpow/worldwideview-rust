# US Drought Monitor Impacts — Drought Impacts Type

WorldWideView Rust data-source package for `arcgis.70c819540b15.l0`.

ArcGIS FeatureServer layer 'Drought_Impacts_Type' from 'US Drought Monitor Impacts'. Map that shows points where droughts have short- and long-term impacts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=70c819540b15432092a85112a7178f90
- Service: https://services4.arcgis.com/eeULstZhYSemxYF5/arcgis/rest/services/US_Drought_Monitor_Impacts/FeatureServer
- Layer: `Drought_Impacts_Type` (`esriGeometryPoint`)
- Owner: `chloe_trubel`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
