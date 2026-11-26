# PLAN Pinellas Comp Plans — ESI Bird Nests 2000 Pinellas

WorldWideView Rust data-source package for `arcgis.47a2a400e0a6.l3`.

ArcGIS FeatureServer layer 'ESI_Bird_Nests_2000_Pinellas' from 'PLANPinellasCompPlans_WFL1'. This data in this map service is strictly to be used for the PLAN Pinellas Comp Plans. It contains the data to be included in each of the comp plans web maps.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=47a2a400e0a64ce794df7a01aa96d34f
- Service: https://services.arcgis.com/f5HgUpxURgEzTccH/arcgis/rest/services/PLANPinellasCompPlans_WFL1/FeatureServer
- Layer: `ESI_Bird_Nests_2000_Pinellas` (`esriGeometryPoint`)
- Owner: `eGIS_Applications`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
