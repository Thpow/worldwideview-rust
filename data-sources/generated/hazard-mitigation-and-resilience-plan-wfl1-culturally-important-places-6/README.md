# Hazard Mitigation and Resilience Plan — Culturally Important Places

WorldWideView Rust data-source package for `arcgis.6ce2029e12c2.l2`.

ArcGIS FeatureServer layer 'Culturally Important Places' from 'Hazard Mitigation and Resilience Plan_WFL1'. This is a map of the various natural and man-made hazards that impact various critical assets in the U. S. Virgin Islands. This serves as an accompaniment of the print Hazard Mitigation and Resilience Plan (HMRP).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6ce2029e12c24a82b508d19b500501be
- Service: https://services1.arcgis.com/s7sf6tjwacbC63i1/arcgis/rest/services/Hazard_Mitigation_and_Resilience_Plan_WFL1/FeatureServer
- Layer: `Culturally Important Places` (`esriGeometryPoint`)
- Owner: `nikita.beck_uvigeocas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
