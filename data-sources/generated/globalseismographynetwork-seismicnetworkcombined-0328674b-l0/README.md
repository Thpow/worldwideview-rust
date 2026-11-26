# Global Seismography Network — Seismic Network Combined

WorldWideView Rust data-source package for `arcgis.0328674b890f.l0`.

ArcGIS FeatureServer layer 'SeismicNetworkCombined' from 'GlobalSeismographyNetwork'. Network of Seismograph sensor locations operated by USGS' earth quake hazards program and IRIS centers for seismology. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0328674b890f472fb858f5b6b6cd486d
- Service: https://services.arcgis.com/BG6nSlhZSAWtExvp/arcgis/rest/services/GlobalSeismographyNetwork/FeatureServer
- Layer: `SeismicNetworkCombined` (`esriGeometryPoint`)
- Owner: `Esri_TESS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
