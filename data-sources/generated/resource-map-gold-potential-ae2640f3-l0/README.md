# Resource Map — Gold Potential

WorldWideView Rust data-source package for `arcgis.ae2640f3ecf6.l0`.

ArcGIS FeatureServer layer 'Gold Potential' from 'Resource Map'. This map service provides access to most of the Resource Map datasets shown on the GeoAtlas application.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ae2640f3ecf64e69a317d25cece224d2
- Service: https://gis.saskatchewan.ca/egis/rest/services/Economy/Resource_Map/FeatureServer
- Layer: `Gold Potential` (`esriGeometryPolygon`)
- Owner: `Saskatchewan.Government`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
