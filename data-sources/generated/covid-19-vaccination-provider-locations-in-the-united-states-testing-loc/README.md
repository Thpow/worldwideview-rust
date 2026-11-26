# Covid-19 Vaccination Provider Locations in the United States — Testing Locations

WorldWideView Rust data-source package for `arcgis.c50a1a352e94.l0`.

ArcGIS FeatureServer layer 'Testing Locations' from 'Covid-19 Vaccination Provider Locations in the United States'. This view layer includes COVID-19 vaccine provider locations sourced by GISCorps volunteers from 3/2020 to 10/2021 from the providers themselves or from government entities, either via their websites, official communications, or Survey123 form submissions from providers.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c50a1a352e944a66aed98e61952051ef
- Service: https://services.arcgis.com/8ZpVMShClf8U8dae/arcgis/rest/services/Covid19_Vaccination_Locations/FeatureServer
- Layer: `Testing Locations` (`esriGeometryPoint`)
- Owner: `htorpey_GC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
