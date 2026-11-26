# NPWS Designated Areas — Special Protection Areas (scoilnet)

WorldWideView Rust data-source package for `arcgis.d931d974ebb1.l0`.

ArcGIS FeatureServer layer 'Special Protection Areas' from 'NPWS Designated Areas'. Designated Natura Areas - comprising Special Protection Areas, Proposed Natural Heritage Areas, Natural Heritage Areas and Special Areas of Conservation.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d931d974ebb141c5b08b260261d604c3
- Service: https://services-eu1.arcgis.com/HyjXgkV6KGMSF3jt/arcgis/rest/services/NPWSDesignatedAreas/FeatureServer
- Layer: `Special Protection Areas` (`esriGeometryPolygon`)
- Owner: `scoilnet`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
