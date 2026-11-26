# Protected Areas

WorldWideView Rust data-source package for `arcgis.51f3416e0391.l0`.

ArcGIS FeatureServer layer 'Protected_Areas' from 'Protected_Areas'. Protected areas within and surrounding the Town of Canmore.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=51f3416e03914b3ab82c3053233da755
- Service: https://services.arcgis.com/USaXRc3mZF0nhsUu/arcgis/rest/services/Protected_Areas/FeatureServer
- Layer: `Protected_Areas` (`esriGeometryPolygon`)
- Owner: `Canmore`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
