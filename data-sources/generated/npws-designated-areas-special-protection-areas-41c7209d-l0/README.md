# NPWS Designated Areas — Special Protection Areas (NPWS Ireland)

WorldWideView Rust data-source package for `arcgis.41c7209da923.l0`.

ArcGIS FeatureServer layer 'Special Protection Areas' from 'NPWS Designated Areas'. Designated Natura 2000 Areas

- ArcGIS item: https://www.arcgis.com/home/item.html?id=41c7209da92341e6b7014087c8229f46
- Service: https://services-eu1.arcgis.com/Jhij7i46ouO8Cc0N/arcgis/rest/services/NPWSDesignatedAreas/FeatureServer
- Layer: `Special Protection Areas` (`esriGeometryPolygon`)
- Owner: `NPWS_Ireland`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
