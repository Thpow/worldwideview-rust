# Airports (Hillsborough County)

WorldWideView Rust data-source package for `arcgis.dd4b4bb5ffad.l0`.

ArcGIS FeatureServer layer 'Airports' from 'Airports'. This dataset consists of outlines of the runways and taxiways of the airports located within Hillsborough County. The terminal buildings for Tampa...

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dd4b4bb5ffad4b23a5281d0f72844bab
- Service: https://services.arcgis.com/apTfC6SUmnNfnxuF/arcgis/rest/services/Airports/FeatureServer
- Layer: `Airports` (`esriGeometryPolygon`)
- Owner: `HillsboroughCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
