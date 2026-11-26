# CAPD State by State Emissions Data

WorldWideView Rust data-source package for `arcgis.c7259da8033c.l0`.

ArcGIS FeatureServer layer 'CAPD_State_by_State_Emissions_Data_' from 'CAPD State by State Emissions Data '. This feature layer includes state-by-state emissions from CSAPR and ARP sources between 1990 and 2022. The map includes state-by-state emissions for SO₂, annual NOₓ, Ozone Season NOₓ, CO₂, and Hg.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c7259da8033c4e1b99187773919cba42
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/CAPD_State_by_State_Emissions_Data_/FeatureServer
- Layer: `CAPD_State_by_State_Emissions_Data_` (`esriGeometryPoint`)
- Owner: `khollerb_EPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
