# UsHist WorldWarII features — D Day Locations

WorldWideView Rust data-source package for `arcgis.2f7262ee8c74.l0`.

ArcGIS FeatureServer layer 'D_Day_Locations' from 'UsHist_WorldWarII_features'. Layers for World War II maps including D-Day, Pearl Harbor and the Japanese Empire.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2f7262ee8c74488d88ca1c7e9a206548
- Service: https://services1.arcgis.com/VAI453sU9tG9rSmh/arcgis/rest/services/UsHist_WorldWarII_features/FeatureServer
- Layer: `D_Day_Locations` (`esriGeometryPoint`)
- Owner: `Maps.com_carto`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
