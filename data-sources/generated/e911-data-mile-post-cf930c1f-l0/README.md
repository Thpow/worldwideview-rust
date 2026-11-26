# E911 Data — Mile Post

WorldWideView Rust data-source package for `arcgis.cf930c1fbe0f.l0`.

ArcGIS FeatureServer layer 'Mile Post' from 'E911 Data'. Mile Post, Cell Towers, Law Zones, Law Reporting Areas, Fire Zones, EMS Zones

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cf930c1fbe0f45b88d40802b959c932e
- Service: https://services1.arcgis.com/qnw9CxcuDG55fwTB/arcgis/rest/services/E911_Data/FeatureServer
- Layer: `Mile Post` (`esriGeometryPoint`)
- Owner: `admin_caribou`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
