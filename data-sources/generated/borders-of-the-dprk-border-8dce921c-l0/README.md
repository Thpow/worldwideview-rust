# Borders of the DPRK — Border

WorldWideView Rust data-source package for `arcgis.8dce921ca3e9.l0`.

ArcGIS FeatureServer layer 'Border' from 'Borders of the DPRK'. Presents maritime and land borders claimed by the DPRK (better known as North Korea). Also shown are contradictory claims by neighbouring countries.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8dce921ca3e94d22bffb797a0db04e55
- Service: https://services.arcgis.com/hkW6eGvd2CYWvCNM/arcgis/rest/services/Borders_of_the_DPRK/FeatureServer
- Layer: `Border` (`esriGeometryPolyline`)
- Owner: `mogis_apac`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
