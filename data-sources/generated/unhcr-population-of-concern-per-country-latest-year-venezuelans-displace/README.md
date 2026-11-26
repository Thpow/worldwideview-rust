# UNHCR — wrl polbnd int population p

WorldWideView Rust data-source package for `arcgis.675f70a7f0b5.l0`.

ArcGIS FeatureServer layer 'wrl_polbnd_int_population_p_unhcr_latest' from 'UNHCR: Population of Concern per country (Latest year) [Venezuelans displaced abroad (VDA)]'. UNHCR data on displacement per country for the latest available year, formatted for mapping purposes. Source and documentation: https://api.unhcr.org/docs/refugee-statistics.html#api-Default-population (https://data.unhcr.org/en/geoservices/ )

- ArcGIS item: https://www.arcgis.com/home/item.html?id=675f70a7f0b54e24ad7f38958fe1a367
- Service: https://gis.unhcr.org/arcgis/rest/services/population/wrl_polbnd_int_population_p_unhcr_latest/FeatureServer
- Layer: `wrl_polbnd_int_population_p_unhcr_latest` (`esriGeometryPoint`)
- Owner: `paulknight@redcross.org.uk_britishredcross`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
