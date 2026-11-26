# SewerSystem — Sanitary Sewer Manholes

WorldWideView Rust data-source package for `arcgis.669d35341a08.l8`.

ArcGIS FeatureServer layer 'Sanitary Sewer Manholes' from 'SewerSystem'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=669d35341a084956b23c5cdb7012f8fb
- Service: https://geocortex.rwsg.org/arcgis/rest/services/ElementsXS/SewerStormwater/FeatureServer
- Layer: `Sanitary Sewer Manholes` (`esriGeometryPoint`)
- Owner: `RWSG116`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
