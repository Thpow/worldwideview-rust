# NWDI equation (victor.norwid ladbs)

WorldWideView Rust data-source package for `arcgis.571592b612d5.l0`.

ArcGIS FeatureServer layer 'L8_PC_90272' from 'Pre-Fire, Pacific Palisades (90272), Soil Moisture Index (Landsat 8, captured 01/06/25)'. Pre-Pacific Palisades, with a PAIRWISE CLIP of the 90272 zip code, fire soil moisture index created using a derivative of the NWDI equation; the higher the value, the better soil moisture. Landsat 8 captured from 01/06/2025. Uploaded 1130 05/05/2025.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=571592b612d54339adbb5fb6a1a51038
- Service: https://services2.arcgis.com/Tt2iDHouBsS4VJzu/arcgis/rest/services/L8_PC_90272/FeatureServer
- Layer: `L8_PC_90272` (`esriGeometryPolygon`)
- Owner: `victor.norwid_ladbs`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
