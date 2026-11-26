# NPWS Designated Areas — Special Protection Areas

WorldWideView Rust data-source package for `arcgis.2831374a4450.l0`.

ArcGIS FeatureServer layer 'Special Protection Areas' from 'NPWS Designated Areas'. NPWS Designated Areas (Natura 2000)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2831374a44504eb28af0a1d680d2f03c
- Service: https://services-eu1.arcgis.com/HyjXgkV6KGMSF3jt/arcgis/rest/services/NPWSDesignatedAreas/FeatureServer
- Layer: `Special Protection Areas` (`esriGeometryPolygon`)
- Owner: `NPWSAdmin_heritagedata`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
