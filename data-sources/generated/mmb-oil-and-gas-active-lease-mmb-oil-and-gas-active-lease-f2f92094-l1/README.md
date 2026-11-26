# MMB Oil and Gas Active Lease

WorldWideView Rust data-source package for `arcgis.f2f9209465f9.l1`.

ArcGIS FeatureServer layer 'MMB Oil and Gas Active Lease' from 'MMB Oil and Gas Active Lease'. Sub-surface trust land acreage with an active oil & gas lease, managed by the Minerals Management Bureau within the DNRC Trust Lands Division. This layer is updated quarterly as leases become active or expire.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f2f9209465f9497ba3f03371a35b44ff
- Service: https://services2.arcgis.com/DRQySz3VhPgOv7Bo/arcgis/rest/services/MMB_Oil_and_Gas_Active_Lease/FeatureServer
- Layer: `MMB Oil and Gas Active Lease` (`esriGeometryPolygon`)
- Owner: `MontanaDNRC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
