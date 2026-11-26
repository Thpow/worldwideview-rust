# Queenstown E and SE Aspect

WorldWideView Rust data-source package for `arcgis.b5c5e735a7e6.l2`.

ArcGIS FeatureServer layer 'Queenstown E and SE Aspect' from 'Queenstown E and SE Aspect'. Aspect derived from 15m NZSoSDEM and reclassified to only depict Easterly and SouthEasterly aspects, which have the majority of avalanche incidents involving people reported to MSC. This aspect has been clipped to the forecast regions and only shows terrain above 900m.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b5c5e735a7e64fc8a0b53c6b0f29e93f
- Service: https://services1.arcgis.com/NIkwK16KnqB4PR1J/arcgis/rest/services/Queenstown_E_and_SE_Aspect/FeatureServer
- Layer: `Queenstown E and SE Aspect` (`esriGeometryPolygon`)
- Owner: `aubrey.miller_otago`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
