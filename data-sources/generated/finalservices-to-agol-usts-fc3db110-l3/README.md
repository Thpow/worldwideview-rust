# Final Services to AGOL — USTs

WorldWideView Rust data-source package for `arcgis.fc3db110cdd6.l3`.

ArcGIS FeatureServer layer 'USTs' from 'FinalServices_to_AGOL'. BCRC

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fc3db110cdd64050bef5a38dc0af7d82
- Service: https://services.arcgis.com/pwNwIGBE7M7VOXjQ/arcgis/rest/services/FinalServices_to_AGOL/FeatureServer
- Layer: `USTs` (`esriGeometryPoint`)
- Owner: `agoadmin_stone_env`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
