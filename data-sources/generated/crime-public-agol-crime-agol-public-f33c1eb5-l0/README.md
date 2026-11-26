# Crime Public AGOL — Crime AGOL Public

WorldWideView Rust data-source package for `arcgis.f33c1eb54e5b.l0`.

ArcGIS FeatureServer layer 'Crime_AGOL_Public' from 'Crime_Public_AGOL'. Crime Data for past 365 Days. This data is refreshed daily. The most recent data is 7 days prior to the current date.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f33c1eb54e5b4e638e8c6291e0bcfce3
- Service: https://services2.arcgis.com/t3tlzCPfmaQzSWAk/arcgis/rest/services/Crime_Public_AGOL/FeatureServer
- Layer: `Crime_AGOL_Public` (`esriGeometryPoint`)
- Owner: `gisteam_CPD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
