# Recreation Complex Public — Areas of Interest

WorldWideView Rust data-source package for `arcgis.52957018e3dd.l0`.

ArcGIS FeatureServer layer 'Areas of Interest' from 'Recreation Complex_Public'. The Recreation Complex is located between Sheridan and Ranchester on Keystone Road. The County obtained the property, comprised of 560 acres, from the BLM. The Sheridan County Sportsman Association and the Flying Cowboys lease the area for their recreation activities, from the County. The area is managed by agreement with the Sheridan County Fair A

- ArcGIS item: https://www.arcgis.com/home/item.html?id=52957018e3dd4f96859ef2409becdf14
- Service: https://services5.arcgis.com/V4b98G4pSkzvUam9/arcgis/rest/services/Recreation_Complex/FeatureServer
- Layer: `Areas of Interest` (`esriGeometryPolygon`)
- Owner: `rimmell`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
