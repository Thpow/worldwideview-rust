# Sewerage Companies GB: Sewerage_Companies_GB

WorldWideView Rust data-source package for `arcgis.594e99ab773d.l12`.

ArcGIS FeatureServer layer 'Sewerage_Companies_GB' from 'Sewerage Companies GB'. Sewerage Companies England and Wales merged with border for Scotland (the boundary for Scottish Water) to form a map of sewerage companies in Great Britain.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=594e99ab773d40ca80732853b8df6383
- Service: https://services3.arcgis.com/Bb8lfThdhugyc4G3/arcgis/rest/services/Sewerage_Companies_GB/FeatureServer
- Layer: `Sewerage_Companies_GB` (`esriGeometryPolygon`)
- Owner: `RTharry`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
