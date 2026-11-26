# NWDI equation

WorldWideView Rust data-source package for `arcgis.74d719a5e4e1.l0`.

ArcGIS FeatureServer layer 'L9_PC_90272' from 'Post-Fire, Pacific Palisades (90272), Soil Moisture Index (Landsat 9, captured 04/20/25)'. Post-Pacific Palisades, with a PAIRWISE CLIP of the 90272 zip code, fire soil moisture index created using a derivative of the NWDI equation; the higher the value, the better soil moisture. Landsat 9 captured from 04/20/2025. Uploaded 1109 05/05/2025.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=74d719a5e4e148a1927bc063f986b58c
- Service: https://services2.arcgis.com/Tt2iDHouBsS4VJzu/arcgis/rest/services/L9_PC_90272/FeatureServer
- Layer: `L9_PC_90272` (`esriGeometryPolygon`)
- Owner: `victor.norwid_ladbs`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
