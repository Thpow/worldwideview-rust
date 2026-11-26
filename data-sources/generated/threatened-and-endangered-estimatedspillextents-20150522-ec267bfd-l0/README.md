# Threatened and Endangered

WorldWideView Rust data-source package for `arcgis.ec267bfdf9c5.l0`.

ArcGIS FeatureServer layer 'EstimatedSpillExtents_20150522' from 'Threatened_and_Endangered'. This map service contains Threatened and Endangered species whose habitat area intersects the Refugio Oil Spill near Santa Barbara. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ec267bfdf9c54e2b9bde1134f0af642c
- Service: https://services.arcgis.com/DO4gTjwJVIJ7O9Ca/arcgis/rest/services/Threatened_and_Endangered/FeatureServer
- Layer: `EstimatedSpillExtents_20150522` (`esriGeometryPolygon`)
- Owner: `EsriDRP_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
