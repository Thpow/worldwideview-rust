# BwH Bangor - Habitat Data — Atlantic Salmon Habitat

WorldWideView Rust data-source package for `arcgis.a680fef260f6.l0`.

ArcGIS FeatureServer layer 'Atlantic_Salmon_Habitat' from 'BwH Bangor - Habitat Data'. Maine Beginning with Habitat data clipped to Bangor https://www.maine.gov/ifw/fish-wildlife/wildlife/beginning-with-habitat/index.html

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a680fef260f6436f84bb7d791bb4ae55
- Service: https://services1.arcgis.com/yIxdYDwtUG29jfAN/arcgis/rest/services/BwH_Bangor/FeatureServer
- Layer: `Atlantic_Salmon_Habitat` (`esriGeometryPolyline`)
- Owner: `BangorGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
