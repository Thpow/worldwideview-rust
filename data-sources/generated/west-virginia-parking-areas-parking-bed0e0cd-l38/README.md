# West Virginia Parking Areas — Parking

WorldWideView Rust data-source package for `arcgis.bed0e0cd6a30.l38`.

ArcGIS FeatureServer layer 'Parking' from 'West Virginia Parking Areas'. This dataset represents designated parking areas associated with public lands in West Virginia, including hunter access parking (such as on Wildlife Management Areas and State Forests) and general parking (such as on State Parks, Wildlife Viewing Areas, and other public recreation sites).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bed0e0cd6a3045a49dabcb023248299f
- Service: https://services9.arcgis.com/SQbkdxLkuQJuLGtx/arcgis/rest/services/West_Virginia_Parking_Areas/FeatureServer
- Layer: `Parking` (`esriGeometryPoint`)
- Owner: `bbachman_WVDNR`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
