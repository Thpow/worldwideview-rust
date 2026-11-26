# West Virginia Camping Areas — Campgrounds

WorldWideView Rust data-source package for `arcgis.2b108766360d.l40`.

ArcGIS FeatureServer layer 'Campgrounds' from 'West Virginia Camping Areas'. This dataset represents campgrounds and individual campsites located on public lands throughout West Virginia. It includes both developed camping facilities and primitive camping areas managed by the West Virginia Division of Natural Resources (WVDNR) and partner agencies.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2b108766360d4c20bc298dbdfaebd1ed
- Service: https://services9.arcgis.com/SQbkdxLkuQJuLGtx/arcgis/rest/services/West_Virginia_Camping_Areas/FeatureServer
- Layer: `Campgrounds` (`esriGeometryPoint`)
- Owner: `bbachman_WVDNR`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
