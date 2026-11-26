# WS77 Instrumentation

WorldWideView Rust data-source package for `arcgis.206381c08038.l0`.

ArcGIS FeatureServer layer 'WS77_Instrumentation' from 'WS77 Instrumentation'. The purpose of the dataset is for easy identification of certain field instruments in the Santee Experimental Forest. As a research forest, locations of these instruments are vital for research efforts in the region. Also, temporal data collected from the instruments can be linked to each instrument to make for easy data viewing and analysis.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=206381c08038473c90d5ff70db6baf21
- Service: https://services1.arcgis.com/5Gtv38l8677OspKm/arcgis/rest/services/WS77_Instrumentation/FeatureServer
- Layer: `WS77_Instrumentation` (`esriGeometryPoint`)
- Owner: `cizlerew`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
