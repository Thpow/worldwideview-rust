# Crime Data — Crime Data - Past 12 Months

WorldWideView Rust data-source package for `arcgis.82ceb2e5c179.l1`.

ArcGIS FeatureServer layer 'Crime Data - Past 12 Months' from 'Crime_Data'. This data is the approximate point locations of select offense types for the previous 12 months for mapping purposes. Read the metadata for more info.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=82ceb2e5c1794ef4ba9cd80699ef3536
- Service: https://services2.arcgis.com/1UvBaQ5y1ubjUPmd/arcgis/rest/services/Crime_Data/FeatureServer
- Layer: `Crime Data - Past 12 Months` (`esriGeometryPoint`)
- Owner: `PCWA_OpenData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
