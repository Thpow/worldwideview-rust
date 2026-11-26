# mECO Chemical Treatments

WorldWideView Rust data-source package for `arcgis.857048d5773d.l0`.

ArcGIS FeatureServer layer 'ChemicalTreatments' from 'mECO_ChemicalTreatments'. A service for adding chemical treatment areas and herbicide log records using Survey123.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=857048d5773d4e4fb81b0247ed4561c6
- Service: https://utility.arcgis.com/usrsvcs/servers/857048d5773d4e4fb81b0247ed4561c6/rest/services/Survey123/mECO_ChemicalTreatments/FeatureServer
- Layer: `ChemicalTreatments` (`esriGeometryPolygon`)
- Owner: `LakeCounty_ForestPreserves`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
