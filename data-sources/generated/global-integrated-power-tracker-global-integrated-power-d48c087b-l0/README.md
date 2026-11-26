# Global Integrated Power Tracker — Global Integrated Power

WorldWideView Rust data-source package for `arcgis.d48c087b6d81.l0`.

ArcGIS FeatureServer layer 'Global_Integrated_Power' from 'Global Integrated Power Tracker'. The Global Integrated Power Tracker is a multi-sector dataset of power stations and facilities worldwide from the Global Energy Monitor. The tracker provides unit-level information on thermal power (coal, oil, gas, nuclear, geothermal, bioenergy) and renewables (solar, wind, hydro). The layer is updated semi-annually.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d48c087b6d8141599d4923e70e610fca
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/Global_Integrated_Power_v1/FeatureServer
- Layer: `Global_Integrated_Power` (`esriGeometryPoint`)
- Owner: `esri_environment`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
