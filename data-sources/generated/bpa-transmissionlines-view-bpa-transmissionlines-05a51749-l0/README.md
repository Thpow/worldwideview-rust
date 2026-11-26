# BPA Transmission Lines View — BPA Transmission Lines

WorldWideView Rust data-source package for `arcgis.05a51749358d.l0`.

ArcGIS FeatureServer layer 'BPA_TransmissionLines' from 'BPA_TransmissionLines_View'. This dataset represents Bonneville Power Administration Transmission lines within the Pacific Northwest.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=05a51749358d4d75910b724ce3858354
- Service: https://services3.arcgis.com/Iz3chmSt4P7oOoZy/arcgis/rest/services/BPA_TransmissionLines_View/FeatureServer
- Layer: `BPA_TransmissionLines` (`esriGeometryPolyline`)
- Owner: `BPA_Publish`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
