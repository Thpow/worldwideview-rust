# Administrative Lake Management Plan

WorldWideView Rust data-source package for `arcgis.2dd6880f4f14.l0`.

ArcGIS FeatureServer layer 'Administrative Lake Management Plan' from 'Administrative Lake Management Plan'. This feature service layer shows the rules and regulations of existing lake management plans in the Matanuska-Susitna Borough. Lakes are displayed as polygon features, and their attributes contain the recreational regulations that help to support the health of the lake ecosystem and the recreational users.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2dd6880f4f1442fa9371c9c334555a39
- Service: https://maps.matsugov.us/map/rest/services/OpenData/Administrative_LakeManagementPlan/FeatureServer
- Layer: `Administrative Lake Management Plan` (`esriGeometryPolygon`)
- Owner: `MatSuBorough`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
