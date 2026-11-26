# BPA Transmission Lines

WorldWideView Rust data-source package for `arcgis.857ae1de3d95.l0`.

ArcGIS FeatureServer layer 'BPA_TransmissionLines' from 'BPA Transmission Lines'. This dataset represents Bonneville Power Administration Transmission lines within the Pacific Northwest.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=857ae1de3d9543c5a56f4545eaa110a9
- Service: https://services3.arcgis.com/Iz3chmSt4P7oOoZy/arcgis/rest/services/BPA_TransmissionLines_View/FeatureServer
- Layer: `BPA_TransmissionLines` (`esriGeometryPolyline`)
- Owner: `Marion_County`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
