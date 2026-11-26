# UWB Carbon Biomass and Soil Organic Carbon Flux — Gnsspoints SoilCores

WorldWideView Rust data-source package for `arcgis.6683fcc39552.l0`.

ArcGIS FeatureServer layer 'GNSSPOINTS_SoilCores' from 'UWB Carbon Biomass and Soil Organic Carbon Flux_WFL1'. UW Bothell and North Creek wetland orthomosaic and digital surface model obtained with DJI Mavic 3M drone. GNSS coordinates for soil sample sites including soil moisture, bulk density and organic matter content. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6683fcc3955248699567e9bd5704ff51
- Service: https://services9.arcgis.com/5vlTVTGXwMJ997Fg/arcgis/rest/services/UWB_Carbon_Biomass_and_Soil_Organic_Carbon_Flux_WFL1/FeatureServer
- Layer: `GNSSPOINTS_SoilCores` (`esriGeometryPoint`)
- Owner: `sgholson_342W23`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
