# Holocene Volcanos verdensvulkaner

WorldWideView Rust data-source package for `arcgis.6ef41b138b1d.l0`.

ArcGIS FeatureServer layer 'Holocene_Volcanos_verdensvulkaner' from 'Verdens vulkaner'. Data er fra Living Atlas med titlen: Global Holocene Volcanoes". Der er oprettet nye felter med dansk info i Pro og datalaget er genpubliceret. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6ef41b138b1d43c2a1d96325fc0e4978
- Service: https://services1.arcgis.com/w93fLDVxj2E1YqLk/arcgis/rest/services/Verdens_vulkaner/FeatureServer
- Layer: `Holocene_Volcanos_verdensvulkaner` (`esriGeometryPoint`)
- Owner: `Geoinfo_Skolegis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
