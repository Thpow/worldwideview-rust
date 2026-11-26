# USDA Farmers Market Directory — National Farmers Market Directory

WorldWideView Rust data-source package for `arcgis.80fe3ef3865f.l1`.

ArcGIS FeatureServer layer 'National_Farmers_Market_Directory' from 'USDA Farmers Market Directory'. This layer shows locations from the USDA National Farmers Market Directory as of March 2nd, 2020.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=80fe3ef3865f45e49557d044311e3939
- Service: https://services.arcgis.com/ue9rwulIoeLEI9bj/arcgis/rest/services/National_Farmers_Market_Directory/FeatureServer
- Layer: `National_Farmers_Market_Directory` (`esriGeometryPoint`)
- Owner: `EsriTrainingSvc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
