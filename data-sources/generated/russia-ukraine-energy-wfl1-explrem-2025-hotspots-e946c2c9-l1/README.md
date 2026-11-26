# Russia Ukraine Energy — ExplRem 2025 HotSpots

WorldWideView Rust data-source package for `arcgis.e946c2c98d08.l1`.

ArcGIS FeatureServer layer 'ExplRem_2025_HotSpots' from 'Russia_Ukraine_Energy_WFL1'. This project examines the ongoing conflict between Russia and Ukraine from 2022-25. It looks at fatalities resulting from battles and remote violence. It also examines population change over the same time period and looks to see whether change has happened in regions with powerplants. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e946c2c98d084517b53c5aac936478d4
- Service: https://services3.arcgis.com/iuNbZYJOrAYBrPyC/arcgis/rest/services/Russia_Ukraine_Energy_WFL1/FeatureServer
- Layer: `ExplRem_2025_HotSpots` (`esriGeometryPoint`)
- Owner: `evinoy01_TuftsGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
