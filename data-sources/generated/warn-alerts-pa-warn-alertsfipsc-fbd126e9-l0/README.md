# WARN Alerts PA — WARN AlertsFIPSC

WorldWideView Rust data-source package for `arcgis.fbd126e9515a.l0`.

ArcGIS FeatureServer layer 'WARN_AlertsFIPSC' from 'WARN Alerts PA'. The WARN_AlertsFIPSC feature class captures all critical metadata for emergency alerts. The layer is using the combination of: - state_fips / county_fips for PA location filtering, - severity / urgency for prioritization, - cmac_* fields for message tracking, - wea90 / wea360 for mobile alerts, A user can create dashboards, map visualizations, or a

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fbd126e9515a43ffb49dea88fe36942f
- Service: https://services2.arcgis.com/xtuWQvb2YQnp0z3F/arcgis/rest/services/WARN_Alerts_PA/FeatureServer
- Layer: `WARN_AlertsFIPSC` (`esriGeometryPolygon`)
- Owner: `dkobre_pema`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
