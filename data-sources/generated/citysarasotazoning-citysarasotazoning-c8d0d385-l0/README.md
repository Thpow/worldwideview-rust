# CitySarasotaZoning: CitySarasotaZoning

WorldWideView Rust data-source package for `arcgis.c8d0d385abfd.l0`.

ArcGIS FeatureServer layer 'CitySarasotaZoning' from 'CitySarasotaZoning'. The City of Sarasota Zoning layer contains zoning designation polys for the City of Sarasota.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c8d0d385abfd42fb8a5e885be928374a
- Service: https://ags3.scgov.net/server/rest/services/Hosted/CitySarasotaZoning/FeatureServer
- Layer: `CitySarasotaZoning` (`esriGeometryPolygon`)
- Owner: `dcoley_sarco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
