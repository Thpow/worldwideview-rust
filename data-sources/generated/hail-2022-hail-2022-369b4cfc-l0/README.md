# Hail 2022

WorldWideView Rust data-source package for `arcgis.369b4cfc5aab.l0`.

ArcGIS FeatureServer layer 'Hail 2022' from 'Hail 2022'. A Feature Layer to display the historical severe weather of hail in Mississippi.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=369b4cfc5aab4780913e924e5eb0f9d6
- Service: https://services1.arcgis.com/fI7ToVSY6ywRM8Si/arcgis/rest/services/Hail_2022/FeatureServer
- Layer: `Hail 2022` (`esriGeometryPolyline`)
- Owner: `cdsmith@mema.ms.gov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
