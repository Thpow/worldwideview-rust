# Significant Global Volcanic Eruptions — SVGE A

WorldWideView Rust data-source package for `arcgis.3318aafcd304.l0`.

ArcGIS FeatureServer layer 'SVGE_A' from 'Significant Global Volcanic Eruptions'. This feature layer, utilizing data from the National Oceanic and Atmospheric Administration, displays global locations of significant volcanic eruptions. This layer is checked annually for updates. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3318aafcd304414bb8da481d173c551d
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/test_Significant_Global_Volcanic_Eruptions_1/FeatureServer
- Layer: `SVGE_A` (`esriGeometryPoint`)
- Owner: `Federal_User_Community`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
