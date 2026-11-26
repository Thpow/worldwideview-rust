# smoke free areas

WorldWideView Rust data-source package for `arcgis.29b619359ba0.l3`.

ArcGIS FeatureServer layer 'smoke_free_areas' from 'smokefree_areas'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=29b619359ba044999a84feacb580c160
- Service: https://services1.arcgis.com/KGdHCCUjGBpOPPac/arcgis/rest/services/smokefree_areas/FeatureServer
- Layer: `smoke_free_areas` (`esriGeometryPolygon`)
- Owner: `AgolPower`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
