# Streams

WorldWideView Rust data-source package for `arcgis.a16bc3d23a1c.l0`.

ArcGIS FeatureServer layer 'Streams' from 'Streams'. The stream GIS dataset depicts the hydrography lines of all flowing water features within Hillsborough County and is intended to use for geographic display and...

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a16bc3d23a1c44259b71ff2f35b15565
- Service: https://services.arcgis.com/apTfC6SUmnNfnxuF/arcgis/rest/services/Streams/FeatureServer
- Layer: `Streams` (`esriGeometryPolyline`)
- Owner: `HillsboroughCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
