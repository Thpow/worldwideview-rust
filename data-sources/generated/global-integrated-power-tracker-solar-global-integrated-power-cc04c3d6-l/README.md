# Global Integrated Power Tracker-solar — Global Integrated Power

WorldWideView Rust data-source package for `arcgis.cc04c3d656de.l0`.

ArcGIS FeatureServer layer 'Global_Integrated_Power' from 'Global Integrated Power Tracker-solar'. The Global Integrated Power Tracker is a multi-sector dataset of power stations and facilities worldwide. The tracker provides unit-level information on thermal power (coal, oil, gas, nuclear, geothermal, bioenergy) and renewables (solar, wind, hydro). The layer is updated semi-annually.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cc04c3d656de47a4837ae5bff4fc474c
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/Global_Integrated_Power_v1/FeatureServer
- Layer: `Global_Integrated_Power` (`esriGeometryPoint`)
- Owner: `ltirak`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
