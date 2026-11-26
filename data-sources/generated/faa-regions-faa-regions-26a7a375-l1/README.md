# FAA Regions

WorldWideView Rust data-source package for `arcgis.26a7a37567a6.l1`.

ArcGIS FeatureServer layer 'FAA Regions' from 'FAA Regions'. The FAA Regions act as a link between the national level and the local level, assisting in addressing the needs and concerns of regional employees, state aviation officials, local congressional offices, aviation stakeholders, and the public.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=26a7a37567a649ad8653474a1c0a439c
- Service: https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/NTAD_DOT_FAA_Regions/FeatureServer
- Layer: `FAA Regions` (`esriGeometryPolygon`)
- Owner: `USDOT_BTS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
