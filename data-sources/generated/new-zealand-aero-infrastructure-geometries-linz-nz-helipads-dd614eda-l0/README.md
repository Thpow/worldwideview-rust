# New Zealand Aero Infrastructure Geometries (LINZ) — NZ Helipads

WorldWideView Rust data-source package for `arcgis.dd614eda845e.l0`.

ArcGIS FeatureServer layer 'NZ Helipads' from 'New Zealand Aero Infrastructure Geometries (LINZ)'. Dataset containing LINZ geometries of Airspace Infrastructure including Helipads, Runways and Airports in New Zealand. Data Source: https://koordinates.com/

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dd614eda845e4e9f87e447d8be159619
- Service: https://services.arcgis.com/XTtANUDT8Va4DLwI/arcgis/rest/services/New_Zealand_Aero_Infrastructure/FeatureServer
- Layer: `NZ Helipads` (`esriGeometryPoint`)
- Owner: `ewc_eaglegis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
