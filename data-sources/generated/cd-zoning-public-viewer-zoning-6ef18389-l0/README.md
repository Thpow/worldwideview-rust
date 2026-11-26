# CD Zoning Public Viewer — Zoning

WorldWideView Rust data-source package for `arcgis.6ef1838967ee.l0`.

ArcGIS FeatureServer layer 'Zoning' from 'CD Zoning Public Viewer'. The purpose of the data is to show the ordinances and zoning information for the City of Gig Harbor.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6ef1838967ee448bb8e3c5e98ac5bda0
- Service: https://services3.arcgis.com/FjNT4j1knnY5Wsw5/arcgis/rest/services/Zoning_Public_Viewer/FeatureServer
- Layer: `Zoning` (`esriGeometryPolygon`)
- Owner: `simmonsm_GigHarbor`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
