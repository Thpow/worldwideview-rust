# Airport Zoning — Runway Safety Area

WorldWideView Rust data-source package for `arcgis.a8fe87ead50a.l1128`.

ArcGIS FeatureServer layer 'Runway Safety Area' from 'Airport Zoning'. Airport Zoning layers for Taylor Municipal Airport. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a8fe87ead50a49b7b400ea72720c8122
- Service: https://services7.arcgis.com/SQVxkeGOcRYhZqOD/arcgis/rest/services/Airport_Zoning/FeatureServer
- Layer: `Runway Safety Area` (`esriGeometryPolygon`)
- Owner: `CityOfTaylorGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
