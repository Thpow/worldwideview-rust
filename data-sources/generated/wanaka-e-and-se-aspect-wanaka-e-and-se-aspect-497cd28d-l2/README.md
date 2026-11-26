# Wanaka E and SE Aspect

WorldWideView Rust data-source package for `arcgis.497cd28db99a.l2`.

ArcGIS FeatureServer layer 'Wanaka E and SE Aspect' from 'Wanaka E and SE Aspect'. Aspect derived from 15m NZSoSDEM and reclassified to only depict Easterly and SouthEasterly aspects, which have the majority of avalanche incidents involving people reported to MSC. This aspect has been clipped to the forecast regions and only shows terrain above 900m.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=497cd28db99a423f964529f4848d650e
- Service: https://services1.arcgis.com/NIkwK16KnqB4PR1J/arcgis/rest/services/Wanaka_E_and_SE_Aspect/FeatureServer
- Layer: `Wanaka E and SE Aspect` (`esriGeometryPolygon`)
- Owner: `aubrey.miller_otago`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
