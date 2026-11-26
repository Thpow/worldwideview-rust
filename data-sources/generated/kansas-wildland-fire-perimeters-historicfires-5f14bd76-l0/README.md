# Kansas Wildland Fire Perimeters — Historic Fires

WorldWideView Rust data-source package for `arcgis.5f14bd769a60.l0`.

ArcGIS FeatureServer layer 'HistoricFires' from 'Kansas Wildland Fire Perimeters'. A fire perimeter of the large fires and/or large fire events that have impacted Kansas. Includes dates and acreage. This data was created by using mainly aerial imagery to determine the burn scar and some ground truthing.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5f14bd769a604eada8ffbd770845218c
- Service: https://services.arcgis.com/djZgF6YJCuO8rbmH/arcgis/rest/services/Wildfire_Perimeters_-_Reported_209s/FeatureServer
- Layer: `HistoricFires` (`esriGeometryPolygon`)
- Owner: `KFS_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
