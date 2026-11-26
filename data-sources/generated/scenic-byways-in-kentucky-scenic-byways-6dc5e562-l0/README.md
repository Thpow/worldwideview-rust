# Scenic Byways in Kentucky — Scenic Byways

WorldWideView Rust data-source package for `arcgis.6dc5e5627b00.l0`.

ArcGIS FeatureServer layer 'Scenic Byways' from 'Scenic Byways in Kentucky'. The Scenic Byways in Kentucky dataset is a subset of KYTC road centerlines that reflect roadsides and viewsheds nationally recognized for their unique scenic, historic, cultural, natural, recreational or archaeological value.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6dc5e5627b00409a92af1dc97103bdab
- Service: https://services2.arcgis.com/CcI36Pduqd0OR4W9/arcgis/rest/services/Scenic_Byways_Public/FeatureServer
- Layer: `Scenic Byways` (`esriGeometryPolyline`)
- Owner: `KYTCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
